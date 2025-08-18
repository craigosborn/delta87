#![cfg(feature = "cli")]

use delta87::Delta87;
use futures::StreamExt;
use std::path::{Path, PathBuf};
use std::{env, process};
use tokio::fs;

type Result<T> = std::result::Result<T, String>;

fn usage() -> String {
    "usage: delta87 <input.d87 | input_dir> <output_file.png | output_dir/template.tif>".into()
}

#[tokio::main]
pub async fn main() {
    let (input, output) = parse_args();

    match convert(&input, &output).await {
        Ok(msg) => println!("{msg}"),
        Err(e) => {
            eprintln!("Error: {e}");
            process::exit(1);
        }
    }
}

fn parse_args() -> (PathBuf, PathBuf) {
    let mut args = env::args_os();
    let _bin = args.next();

    let Some(input) = args.next() else {
        eprintln!("{}", usage());
        process::exit(2);
    };
    let Some(output) = args.next() else {
        eprintln!("{}", usage());
        process::exit(2);
    };

    (PathBuf::from(input), PathBuf::from(output))
}

async fn convert(input: &Path, output: &Path) -> Result<String> {
    if input.is_file() {
        if let Some(parent) = output.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        convert_file(&input, &output)
            .await
            .map(|_| format!("converted file and saved to {}", output.display()))
    } else if input.is_dir() {
        convert_dir(&input, &output).await
    } else {
        Err(format!("{} is neither file nor directory", input.display()))
    }
}

async fn convert_dir(dir: &Path, template: &Path) -> Result<String> {
    let output_ext = template.extension().ok_or_else(|| {
        format!(
            "bad extension on {} (try: output/template.jpg)",
            template.display()
        )
    })?;

    let output_dir = template.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(output_dir)
        .await
        .map_err(|e| format!("failed to create {}: {e}", output_dir.display()))?;

    let mut entries = fs::read_dir(dir)
        .await
        .map_err(|e| format!("failed to read {}: {e}", dir.display()))?;

    let mut tasks = futures::stream::FuturesUnordered::new();

    while let Ok(Some(entry)) = entries.next_entry().await {
        let Ok(file_type) = entry.file_type().await else {
            continue;
        };
        if !file_type.is_file() {
            continue;
        }

        let input = entry.path();
        let Some(name) = input.file_stem() else {
            eprintln!("skip {}: no file stem", input.display());
            continue;
        };

        let mut output = PathBuf::from(output_dir);
        output.push(name);
        output.set_extension(output_ext);

        tasks.push(tokio::spawn(
            async move { convert_file(&input, &output).await },
        ));
    }

    let mut successes = 0_usize;
    let mut failures = 0_usize;

    while let Some(joined) = tasks.next().await {
        match joined {
            Ok(Ok(_)) => successes += 1,
            Ok(Err(e)) => {
                eprintln!("Error: {e}");
                failures += 1;
            }
            Err(join_err) => {
                eprintln!("Error: task panicked: {join_err}");
                failures += 1;
            }
        }
    }

    if successes > 0 {
        Ok(format!(
            "converted {successes} files with {failures} failure(s)"
        ))
    } else {
        Err(format!("converted 0 files"))
    }
}

async fn convert_file(input: &Path, output: &Path) -> Result<()> {
    let input_name = input.file_name().unwrap_or_default().to_string_lossy();
    let output_name = input.file_name().unwrap_or_default().to_string_lossy();

    let bytes = fs::read(&input)
        .await
        .map_err(|e| format!("failed to read {input_name}: {e}"))?;

    let d87 = Delta87::decode(&bytes)
        .map_err(|e| format!("{e}, does {input_name} use delta87 encoding?"))?;
    let img = d87.into_image()?;

    img.save(&output)
        .map_err(|e| format!("failed to save {output_name}: {e}"))
}

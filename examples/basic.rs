use delta87::Delta87;

const INPUT: &str = "data/sample.d87";
const OUTPUT: &str = "data/output.png";

fn main() {
    println!("delta87: basic example");

    // Load file
    println!("Loading file {INPUT}");
    let bytes = std::fs::read(INPUT).unwrap();

    // Decode bytes
    let d87 = Delta87::decode(&bytes).unwrap();
    println!("Decoded {}", d87.header);

    // Convert to image
    let img = d87.into_image().unwrap();

    // Save converted image
    img.save(OUTPUT).unwrap();
    println!("Saved image to {OUTPUT}");
}

# delta87

A Rust library and CLI tool for decoding ``delta87`` files into a raster images. 
The format is a variation on **Differential Pulse Code Modulation (DPCM)** with the following characteristics:

- **Byte-biased deltas**: most bytes represent deltas relative to the previous sample, biased around `0x87`.  
- **Absolute refresh codes**: values `<0x10` act as escape codes, combining with the next byte to form a 12-bit absolute sample.  
- **Lossless**: decoding reconstructs 16-bit pixel values without approximation.

This crate provides:

- A **Rust library** for decoding byte streams into raster sample arrays.  
- A **CLI tool** for converting encoded files into standard image formats. 

## Examples

Command line
```bash
# Convert encoded file to PNG
delta87 input.d87 output.png

# Convert folder of files to TIFF
delta87 input/folder output/template.tif
```

Rust
```rust
use delta87::Delta87;

let bytes: Vec<u8> = std::fs::read("input.d87")?;

let d87 = Delta87::decode(&bytes).unwrap();
println!("Decoded {}", d87.header);

let img = d87.into_image().unwrap();
img.save("output.png").unwrap();
```

## Build and Install

### Prereqs
- Rust with `cargo`

```bash
cargo build --release
cargo install --path .
```

## Format Overview

Decoding flow:

1. **For each byte**:
  - if `< 0x10`: treat as the high nibble of a 12 bit absolute value
    - combine with the following byte (low 8 bits)
    - push this sample to the output  
  - else: subtract `0x87` and interpret as delta
    - `delta = (byte as i16) - 0x87`
    - add to last output sample and push to output

2. Repeat until end of input

3. Bitshift all samples `<< 4` if desired

This is a mix of differential coding with absolute refresh values.

## Status

- [x] Decoder
- [ ] Encoder
- [x] Rust library
- [x] CLI tool
- [ ] Python bindings
- [ ] Tests

# Bugs and Limitations

- Decoding artifacts in BGGR (RGB) images. Likely related to overflow handling or `0xFF` as a special symbol.
- Bayer filter demosaicking is the simplest possible algorithm. Bilinear interpolation would improve image quality.
- File extensions are not checked. Decoding error is the only indication that a file is not delta87 format.
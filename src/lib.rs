use image::{DynamicImage, ImageBuffer};

mod bayer;
mod dpcm;
mod error;
mod header;

pub use bayer::BayerFormat;
pub use dpcm::unpack;
pub use error::{Delta87Error, Result};
pub use header::Header;

#[derive(Debug, Clone)]
pub struct Delta87 {
    pub header: Header,
    pub samples: Vec<u16>,
}

impl Delta87 {
    pub fn decode(bytes: &[u8]) -> Result<Delta87> {
        let header = Header::parse(&bytes)?;

        if bytes.len() < header.data_start {
            return Err(Delta87Error::FileSmallerThanDataStart);
        }
        let payload = &bytes[header.data_start..];

        let n = header.width as usize * header.height as usize;
        let samples = dpcm::unpack(payload, Some(n));

        Ok(Self { header, samples })
    }

    pub fn to_image(&self) -> Result<DynamicImage> {
        self.clone().into_image()
    }

    pub fn into_image(self) -> Result<DynamicImage> {
        let width = self.header.width as u32;
        let height = self.header.height as u32;

        match self.header.bayer_format {
            BayerFormat::YYYY => {
                // 16bit monochrome
                match ImageBuffer::from_raw(width, height, self.samples) {
                    Some(img) => Ok(DynamicImage::ImageLuma16(img)),
                    None => Err(Delta87Error::FailedToCreateImage),
                }
            }
            BayerFormat::BGGR => {
                // 16bit color (but its really 8bit)
                let pixels = bayer::demosaic_bggr(&self.samples, width as usize, height as usize)?;
                match ImageBuffer::from_raw(width, height, pixels) {
                    Some(img) => Ok(DynamicImage::ImageRgb16(img)),
                    None => Err(Delta87Error::FailedToCreateImage),
                }
            }
        }
    }
}

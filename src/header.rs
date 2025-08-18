use super::{BayerFormat, Delta87Error, Result};
use std::fmt;

pub const LENGTH_IN_BYTES: usize = 22;

#[derive(Debug, Clone)]
pub struct Header {
    pub magic: String,
    pub version: u8,
    pub width: u16,
    pub height: u16,
    pub bayer_format: BayerFormat,
    pub data_length: usize,
    pub data_start: usize,
    pub encoding: String,
}

impl Header {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < LENGTH_IN_BYTES {
            return Err(Delta87Error::FileSmallerThanHeader);
        }

        let magic_vec = bytes[0..3].to_vec();
        let Ok(magic) = String::from_utf8(magic_vec) else {
            return Err(Delta87Error::BadHeaderMagic);
        };

        let version = bytes[3];
        let height = be_u16(&bytes[4..6]);
        let width = be_u16(&bytes[6..8]);

        let bayer_format = BayerFormat::from_bytes(&bytes[8..12])?;

        let data_length = be_u32(&bytes[12..16]) as usize;
        let data_start = be_u16(&bytes[16..18]) as usize;

        let encoding_vec = bytes[18..22].to_vec();
        let Ok(encoding) = String::from_utf8(encoding_vec) else {
            return Err(Delta87Error::BadHeaderEncoding);
        };

        Ok(Self {
            magic,
            version,
            width,
            height,
            bayer_format,
            data_length,
            data_start,
            encoding,
        })
    }
}

impl fmt::Display for Header {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Header")?;
        writeln!(f, "  [0-3]   magic        {}", self.magic)?;
        writeln!(f, "  [3]     version      {}", self.version)?;
        writeln!(f, "  [4-6]   height       {}", self.width)?;
        writeln!(f, "  [6-8]   width        {}", self.height)?;
        writeln!(f, "  [8-12]  bayer format {}", self.bayer_format)?;
        writeln!(f, "  [12-16] data length  {}", self.data_length)?;
        writeln!(f, "  [16-18] data start   {}", self.data_start)?;
        write!(f, "  [18-22] encoding     {}", self.encoding)
    }
}

fn be_u32(b: &[u8]) -> u32 {
    ((b[0] as u32) << 24) | ((b[1] as u32) << 16) | ((b[2] as u32) << 8) | b[3] as u32
}

fn be_u16(b: &[u8]) -> u16 {
    ((b[0] as u16) << 8) | b[1] as u16
}

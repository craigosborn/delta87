use super::{Delta87Error, Result};
use std::{fmt, str};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BayerFormat {
    YYYY,
    BGGR,
}

impl BayerFormat {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        match str::from_utf8(bytes) {
            Ok(s) => Self::from_string(s),
            _ => Err(Delta87Error::BadBayerFormat),
        }
    }
    pub fn from_string(string: &str) -> Result<Self> {
        match string {
            "YYYY" => Ok(Self::YYYY),
            "BGGR" => Ok(Self::BGGR),
            unknown => Err(Delta87Error::UnknownBayerFormat(unknown.to_string())),
        }
    }
}

impl fmt::Display for BayerFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::YYYY => write!(f, "YYYY"),
            Self::BGGR => write!(f, "BGGR"),
        }
    }
}

pub fn bggr_to_rgb(src: &[u16], w: usize, h: usize) -> Vec<u16> {
    assert!(w % 2 == 0 && h % 2 == 0 && src.len() == w * h);
    let mut out = vec![[0u16; 3]; w * h];

    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let b = src[y * w + x];
            let g = src[y * w + (x + 1)]; // pick the (0,1) green
            let r = src[(y + 1) * w + (x + 1)];
            let rgb = [r, g, b];

            out[y * w + x] = rgb;
            out[y * w + x + 1] = rgb;
            out[(y + 1) * w + x] = rgb;
            out[(y + 1) * w + x + 1] = rgb;
        }
    }
    out.into_iter().flatten().collect()
}

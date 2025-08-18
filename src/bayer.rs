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

pub fn demosaic_bggr(samples: &[u16], width: usize, height: usize) -> Result<Vec<u16>> {
    let n = width * height;
    if samples.len() < n {
        return Err(Delta87Error::InsufficientSamplesToDemosaickImage);
    }

    #[inline]
    fn clamp(value: isize, low: isize, high: isize) -> isize {
        if value < low {
            low
        } else if value > high {
            high
        } else {
            value
        }
    }

    #[inline]
    fn at(samples: &[u16], w: usize, h: usize, x: isize, y: isize) -> u16 {
        let xi = clamp(x, 0, (w as isize) - 1) as usize;
        let yi = clamp(y, 0, (h as isize) - 1) as usize;
        samples[yi * w + xi]
    }

    #[inline]
    fn avg2(a: u16, b: u16) -> u16 {
        ((a as u32 + b as u32) >> 1) as u16
    }
    #[inline]
    fn avg4(a: u16, b: u16, c: u16, d: u16) -> u16 {
        ((a as u32 + b as u32 + c as u32 + d as u32) >> 2) as u16
    }

    let mut out = Vec::with_capacity(n * 3);

    for y in 0..height {
        let yi = y as isize;
        for x in 0..width {
            let xi = x as isize;

            let is_blue_row = (y & 1) == 0;
            let is_blue_col = (x & 1) == 0;
            let is_red_row = !is_blue_row;
            let is_red_col = !is_blue_col;

            let c = at(samples, width, height, xi, yi);

            let (red, green, blue) = if is_blue_row && is_blue_col {
                // B site (BGGR top-left)
                let g_h = avg2(
                    at(samples, width, height, xi - 1, yi),
                    at(samples, width, height, xi + 1, yi),
                );
                let g_v = avg2(
                    at(samples, width, height, xi, yi - 1),
                    at(samples, width, height, xi, yi + 1),
                );
                let g = avg2(g_h, g_v);

                let r = avg4(
                    at(samples, width, height, xi - 1, yi - 1),
                    at(samples, width, height, xi + 1, yi - 1),
                    at(samples, width, height, xi - 1, yi + 1),
                    at(samples, width, height, xi + 1, yi + 1),
                );
                (r, g, c)
            } else if is_red_row && is_red_col {
                // R site
                let g_h = avg2(
                    at(samples, width, height, xi - 1, yi),
                    at(samples, width, height, xi + 1, yi),
                );
                let g_v = avg2(
                    at(samples, width, height, xi, yi - 1),
                    at(samples, width, height, xi, yi + 1),
                );
                let g = avg2(g_h, g_v);

                let b = avg4(
                    at(samples, width, height, xi - 1, yi - 1),
                    at(samples, width, height, xi + 1, yi - 1),
                    at(samples, width, height, xi - 1, yi + 1),
                    at(samples, width, height, xi + 1, yi + 1),
                );
                (c, g, b)
            } else if is_blue_row && is_red_col {
                // G site on Blue row (Gb)
                let r = avg2(
                    at(samples, width, height, xi, yi - 1),
                    at(samples, width, height, xi, yi + 1),
                );
                let b = avg2(
                    at(samples, width, height, xi - 1, yi),
                    at(samples, width, height, xi + 1, yi),
                );
                (r, c, b)
            } else {
                // G site on Red row (Gr)
                let r = avg2(
                    at(samples, width, height, xi - 1, yi),
                    at(samples, width, height, xi + 1, yi),
                );
                let b = avg2(
                    at(samples, width, height, xi, yi - 1),
                    at(samples, width, height, xi, yi + 1),
                );
                (r, c, b)
            };

            out.push(red);
            out.push(green);
            out.push(blue);
        }
    }

    Ok(out)
}

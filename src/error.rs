use std::error::Error;
use std::fmt;

pub type Result<T> = std::result::Result<T, Delta87Error>;

#[derive(Debug)]
pub enum Delta87Error {
    FileSmallerThanHeader,
    BadHeaderMagic,
    BadBayerFormat,
    BadHeaderEncoding,
    FileSmallerThanDataStart,
    UnknownBayerFormat(String),
    InsufficientSamplesToDemosaickImage,
    FailedToCreateImage,
}

impl Error for Delta87Error {}

impl fmt::Display for Delta87Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl From<Delta87Error> for String {
    fn from(err: Delta87Error) -> Self {
        format!("{:?}", err)
    }
}

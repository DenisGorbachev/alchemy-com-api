use core::fmt::{self, Display, Formatter};
use core::str::FromStr;
use errgonomic::handle;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Serialize, Deserialize, Ord, PartialOrd, Eq, PartialEq, Hash, Clone, Debug)]
#[serde(try_from = "String", into = "String")]
pub struct Network(String);

impl Network {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for Network {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<Network> for String {
    fn from(network: Network) -> Self {
        network.0
    }
}

impl FromStr for Network {
    type Err = NetworkFromStrError;

    fn from_str(slug: &str) -> Result<Self, Self::Err> {
        use NetworkFromStrError::*;
        let network = handle!(Self::try_from(slug.to_owned()), TryFromFailed);
        Ok(network)
    }
}

impl TryFrom<String> for Network {
    type Error = TryFromStringForNetworkError;

    fn try_from(slug: String) -> Result<Self, Self::Error> {
        use TryFromStringForNetworkError::*;
        let is_label_len = (1..=63).contains(&slug.len());
        let is_label_bytes = slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
        let is_hyphen_edged = slug.starts_with('-') || slug.ends_with('-');
        match (is_label_len, is_label_bytes, is_hyphen_edged) {
            (true, true, false) => Ok(Self(slug)),
            (is_label_len, is_label_bytes, is_hyphen_edged) => Err(ConversionFailed {
                slug,
                is_label_len,
                is_label_bytes,
                is_hyphen_edged,
            }),
        }
    }
}

#[derive(Error, Eq, PartialEq, Hash, Clone, Debug)]
pub enum TryFromStringForNetworkError {
    #[error("network slug '{slug}' is not a lowercase DNS label")]
    ConversionFailed { slug: String, is_label_len: bool, is_label_bytes: bool, is_hyphen_edged: bool },
}

#[derive(Error, Eq, PartialEq, Hash, Clone, Debug)]
pub enum NetworkFromStrError {
    #[error("failed to convert string into network")]
    TryFromFailed { source: TryFromStringForNetworkError },
}

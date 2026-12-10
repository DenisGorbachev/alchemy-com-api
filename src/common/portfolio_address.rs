use PortfolioAddress::*;
use alloy_primitives::Address as EvmAddress;
use alloy_primitives::hex::FromHexError;
use core::fmt::{self, Display, Formatter};
use core::str::FromStr;
use derive_more::From;
use errgonomic::handle;
use serde_with::{DeserializeFromStr, SerializeDisplay};
use solana_address::Address as SolanaAddress;
use solana_address::error::ParseAddressError;
use thiserror::Error;

#[derive(From, DeserializeFromStr, SerializeDisplay, Eq, PartialEq, Hash, Clone, Copy, Debug)]
pub enum PortfolioAddress {
    Evm(EvmAddress),
    Solana(SolanaAddress),
}

impl FromStr for PortfolioAddress {
    type Err = PortfolioAddressFromStrError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        use PortfolioAddressFromStrError::*;
        if input.starts_with("0x") {
            Ok(Evm(handle!(input.parse::<EvmAddress>(), EvmAddressParseFailed, input: input.to_owned())))
        } else {
            Ok(Solana(handle!(input.parse::<SolanaAddress>(), SolanaAddressParseFailed, input: input.to_owned())))
        }
    }
}

impl Display for PortfolioAddress {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Evm(address) => write!(f, "{address:#x}"),
            Solana(address) => Display::fmt(address, f),
        }
    }
}

#[derive(Error, Debug)]
pub enum PortfolioAddressFromStrError {
    #[error("failed to parse EVM address '{input}'")]
    EvmAddressParseFailed { source: FromHexError, input: String },
    #[error("failed to parse Solana address '{input}'")]
    SolanaAddressParseFailed { source: ParseAddressError, input: String },
}

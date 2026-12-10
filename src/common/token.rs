use crate::{Network, PortfolioAddress, TokenMetadata, TokenPrice};
use alloy_primitives::U256;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Token {
    pub address: PortfolioAddress,
    pub network: Network,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_address: Option<PortfolioAddress>,
    pub token_balance: U256,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_metadata: Option<TokenMetadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_prices: Option<Vec<TokenPrice>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

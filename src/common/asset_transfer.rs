use crate::{AssetTransferCategory, AssetTransferMetadata, Erc1155Metadata, RawContract};
use alloy_primitives::{Address, B256, U64, U256};
use serde::{Deserialize, Serialize};
use serde_with::{NoneAsEmptyString, serde_as};

#[serde_as]
#[derive(Serialize, Deserialize, PartialEq, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AssetTransfer {
    pub category: AssetTransferCategory,
    pub block_num: U64,
    pub from: Address,
    #[serde_as(as = "NoneAsEmptyString")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub erc721_token_id: Option<U256>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub erc1155_metadata: Option<Vec<Erc1155Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_id: Option<U256>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset: Option<String>,
    pub unique_id: String,
    pub hash: B256,
    pub raw_contract: RawContract,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<AssetTransferMetadata>,
}

use alloy_primitives::U256;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Erc1155Metadata {
    pub token_id: U256,
    pub value: U256,
}

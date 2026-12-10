use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Copy, Debug)]
#[serde(rename_all = "lowercase")]
pub enum AssetTransferCategory {
    External,
    Internal,
    Token,
    Erc20,
    Erc721,
    Erc1155,
    Specialnft,
}

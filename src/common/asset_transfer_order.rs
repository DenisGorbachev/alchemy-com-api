use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Copy, Debug)]
#[serde(rename_all = "lowercase")]
pub enum AssetTransferOrder {
    Asc,
    Desc,
}

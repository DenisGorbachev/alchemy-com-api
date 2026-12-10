use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AssetTransferMetadata {
    #[serde(with = "time::serde::rfc3339")]
    pub block_timestamp: OffsetDateTime,
}

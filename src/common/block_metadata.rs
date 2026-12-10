use BlockMetadata::*;
use alloy_primitives::{B256, U64};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Debug)]
#[serde(untagged)]
pub enum BlockMetadata {
    #[serde(rename_all = "camelCase")]
    Block {
        block_number: U64,
        block_hash: B256,
        #[serde(with = "time::serde::rfc3339")]
        block_timestamp: OffsetDateTime,
    },
    Slot {
        slot: u64,
    },
}

impl BlockMetadata {
    pub fn number(&self) -> u64 {
        match self {
            Block {
                block_number,
                ..
            } => block_number.to::<u64>(),
            Slot {
                slot,
            } => *slot,
        }
    }
}

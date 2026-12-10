use crate::Network;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Debug)]
pub struct PartialErrorItem {
    pub network: Network,
    pub message: String,
}

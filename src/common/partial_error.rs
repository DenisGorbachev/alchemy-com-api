use crate::PartialErrorItem;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PartialError {
    pub message: String,
    pub partial_errors: Vec<PartialErrorItem>,
}

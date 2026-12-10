use crate::{AssetTransfer, PagedResponse};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, PartialEq, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GetAssetTransfersResponse {
    pub transfers: Vec<AssetTransfer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_key: Option<String>,
}

impl PagedResponse for GetAssetTransfersResponse {
    fn page_key(&self) -> Option<&str> {
        self.page_key.as_deref()
    }
}

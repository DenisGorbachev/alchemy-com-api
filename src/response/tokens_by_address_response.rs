use crate::{PagedResponse, PartialError, TokensByAddressData};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Debug)]
pub struct TokensByAddressResponse {
    pub data: TokensByAddressData,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<PartialError>,
}

impl PagedResponse for TokensByAddressResponse {
    fn page_key(&self) -> Option<&str> {
        self.data.page_key.as_deref()
    }
}

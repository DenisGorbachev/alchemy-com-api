use crate::{AssetTransferCategory, AssetTransferOrder, PagedRequest};
use alloy_eips::BlockNumberOrTag;
use alloy_primitives::{Address, U64};
use derive_new::new;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[derive(new, Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GetAssetTransfersRequest<'fb, 'tb, 'fa, 'ta, 'e, 'c, 'ca, 'o, 'w, 'm, 'p> {
    #[new(default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_block: Cow<'fb, Option<BlockNumberOrTag>>,
    #[new(default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_block: Cow<'tb, Option<BlockNumberOrTag>>,
    #[new(default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_address: Cow<'fa, Option<Address>>,
    #[new(default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_address: Cow<'ta, Option<Address>>,
    #[new(default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclude_zero_value: Cow<'e, Option<bool>>,
    pub category: Cow<'c, [AssetTransferCategory]>,
    #[new(default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_addresses: Cow<'ca, Option<Vec<Address>>>,
    #[new(default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Cow<'o, Option<AssetTransferOrder>>,
    #[new(default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with_metadata: Cow<'w, Option<bool>>,
    #[new(default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_count: Cow<'m, Option<U64>>,
    #[new(default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_key: Cow<'p, Option<String>>,
}

impl PagedRequest for GetAssetTransfersRequest<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_> {
    fn page_key(&self) -> Option<&str> {
        self.page_key.as_deref()
    }

    fn set_page_key(&mut self, page_key: String) {
        self.page_key = Cow::Owned(Some(page_key));
    }
}

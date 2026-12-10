use crate::{AddressItem, PagedRequest};
use derive_new::new;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[derive(new, Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TokensByAddressRequest<'a, 'm, 'r, 'n, 'e, 'b, 'p> {
    pub addresses: Cow<'a, [AddressItem]>,
    #[new(value = "Cow::Owned(true)")]
    pub with_metadata: Cow<'m, bool>,
    #[new(value = "Cow::Owned(true)")]
    pub with_prices: Cow<'r, bool>,
    #[new(value = "Cow::Owned(true)")]
    pub include_native_tokens: Cow<'n, bool>,
    #[new(value = "Cow::Owned(true)")]
    pub include_erc20_tokens: Cow<'e, bool>,
    #[new(value = "Cow::Owned(false)")]
    pub include_block_metadata: Cow<'b, bool>,
    #[new(default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_key: Cow<'p, Option<String>>,
}

impl PagedRequest for TokensByAddressRequest<'_, '_, '_, '_, '_, '_, '_> {
    fn page_key(&self) -> Option<&str> {
        self.page_key.as_deref()
    }

    fn set_page_key(&mut self, page_key: String) {
        self.page_key = Cow::Owned(Some(page_key));
    }
}

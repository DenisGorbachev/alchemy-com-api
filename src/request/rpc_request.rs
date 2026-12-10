use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Debug)]
pub struct RpcRequest<'j, 'i, 'm, 'p, P: Clone> {
    pub jsonrpc: Cow<'j, str>,
    pub id: Cow<'i, u64>,
    pub method: Cow<'m, str>,
    pub params: Cow<'p, P>,
}

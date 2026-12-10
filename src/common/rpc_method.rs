use crate::ComputeUnits;
use core::num::NonZeroU32;
use std::borrow::Cow;

#[derive(Eq, PartialEq, Hash, Clone, Debug)]
pub struct RpcMethod<'n> {
    pub name: Cow<'n, str>,
    pub compute_units: ComputeUnits,
}

impl RpcMethod<'static> {
    pub const ALCHEMY_GET_ASSET_TRANSFERS: Self = Self::new_static("alchemy_getAssetTransfers", 120);
    pub const ETH_BLOCK_NUMBER: Self = Self::new_static("eth_blockNumber", 10);
    pub const ETH_CALL: Self = Self::new_static("eth_call", 26);
    pub const ETH_CHAIN_ID: Self = Self::new_static("eth_chainId", 5);
    pub const ETH_ESTIMATE_GAS: Self = Self::new_static("eth_estimateGas", 20);
    pub const ETH_FEE_HISTORY: Self = Self::new_static("eth_feeHistory", 10);
    pub const ETH_GAS_PRICE: Self = Self::new_static("eth_gasPrice", 20);
    pub const ETH_GET_BALANCE: Self = Self::new_static("eth_getBalance", 20);
    pub const ETH_GET_BLOCK_BY_NUMBER: Self = Self::new_static("eth_getBlockByNumber", 20);
    pub const ETH_GET_CODE: Self = Self::new_static("eth_getCode", 20);
    pub const ETH_GET_LOGS: Self = Self::new_static("eth_getLogs", 60);
    pub const ETH_GET_STORAGE_AT: Self = Self::new_static("eth_getStorageAt", 20);
    pub const ETH_GET_TRANSACTION_BY_HASH: Self = Self::new_static("eth_getTransactionByHash", 20);
    pub const ETH_GET_TRANSACTION_COUNT: Self = Self::new_static("eth_getTransactionCount", 20);
    pub const ETH_GET_TRANSACTION_RECEIPT: Self = Self::new_static("eth_getTransactionReceipt", 20);
    pub const ETH_MAX_PRIORITY_FEE_PER_GAS: Self = Self::new_static("eth_maxPriorityFeePerGas", 10);
    pub const ETH_SEND_RAW_TRANSACTION: Self = Self::new_static("eth_sendRawTransaction", 50);

    const fn new_static(name: &'static str, compute_units: u32) -> Self {
        let compute_units = NonZeroU32::new(compute_units).expect("always succeeds because every caller in this file passes a non-zero literal");
        Self {
            name: Cow::Borrowed(name),
            compute_units: ComputeUnits(compute_units),
        }
    }
}

use crate::{Network, PortfolioAddress};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash, Clone, Debug)]
pub struct AddressItem {
    pub address: PortfolioAddress,
    pub networks: Vec<Network>,
}

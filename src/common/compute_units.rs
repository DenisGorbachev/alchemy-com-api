use core::num::NonZeroU32;
use derive_more::{Display, From, Into};

#[derive(From, Into, Display, Ord, PartialOrd, Eq, PartialEq, Hash, Clone, Copy, Debug)]
pub struct ComputeUnits(pub NonZeroU32);

use frame_support::{traits::Get, weights::{Weight, constants::RocksDbWeight}};
use core::marker::PhantomData;

/// Weight functions for pallet-counter
pub trait WeightInfo {
    fn increment() -> Weight;
    fn decrement() -> Weight;
    fn reset_counter() -> Weight;
}

/// Weight implementation for generic Substrate node
pub struct SubstrateWeight<T>(PhantomData<T>);

impl<T: frame_system::Config> WeightInfo for SubstrateWeight<T> {
    fn increment() -> Weight {
        Weight::from_parts(5_000_000, 0)
            .saturating_add(T::DbWeight::get().reads(1))
            .saturating_add(T::DbWeight::get().writes(1))
    }

    fn decrement() -> Weight {
        Weight::from_parts(4_500_000, 0)
            .saturating_add(T::DbWeight::get().reads(1))
            .saturating_add(T::DbWeight::get().writes(1))
    }

    fn reset_counter() -> Weight {
        Weight::from_parts(4_000_000, 0)
            .saturating_add(T::DbWeight::get().writes(1))
    }
}

/// Default weights for testing or static use
impl WeightInfo for () {
    fn increment() -> Weight {
        Weight::from_parts(5_000_000, 0)
            .saturating_add(RocksDbWeight::get().reads(1))
            .saturating_add(RocksDbWeight::get().writes(1))
    }

    fn decrement() -> Weight {
        Weight::from_parts(4_500_000, 0)
            .saturating_add(RocksDbWeight::get().reads(1))
            .saturating_add(RocksDbWeight::get().writes(1))
    }

    fn reset_counter() -> Weight {
        Weight::from_parts(4_000_000, 0)
            .saturating_add(RocksDbWeight::get().writes(1))
    }
}

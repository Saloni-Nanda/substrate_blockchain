//! # Counter Pallet
//!
//! A simple counter pallet that allows users to increment and decrement their personal counter.

#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

#[cfg(test)]
mod mock;

#[cfg(test)]
mod tests;

#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;

pub mod weights;
pub use weights::*; // Make sure weights.rs has WeightInfo trait properly defined

#[frame_support::pallet]
pub mod pallet {
    use super::*;
    use frame_support::pallet_prelude::*;
    use frame_system::pallet_prelude::*;

    #[pallet::pallet]
    pub struct Pallet<T>(_);

    /// Configuration trait for the counter pallet
    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// The overarching runtime event type.
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;

        /// Weight information for extrinsics in this pallet.
        type WeightInfo: WeightInfo;
    }

    /// Storage map: AccountId -> u32
    #[pallet::storage]
    #[pallet::getter(fn counter)]
    pub type Counter<T: Config> =
        StorageMap<_, Blake2_128Concat, T::AccountId, u32, ValueQuery>;

    /// Events
    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        CounterIncremented { who: T::AccountId, new_value: u32 },
        CounterDecremented { who: T::AccountId, new_value: u32 },
        CounterReset { who: T::AccountId },
    }

    /// Errors
    #[pallet::error]
    pub enum Error<T> {
        CounterOverflow,
        CounterUnderflow,
    }

    /// Dispatchable functions (extrinsics)
    #[pallet::call]
    impl<T: Config> Pallet<T> {
        #[pallet::call_index(0)]
        #[pallet::weight(T::WeightInfo::increment())]
        pub fn increment(origin: OriginFor<T>) -> DispatchResult {
            let who = ensure_signed(origin)?;
            let current = Counter::<T>::get(&who);
            let new_value = current.checked_add(1).ok_or(Error::<T>::CounterOverflow)?;
            Counter::<T>::insert(&who, new_value);
            Self::deposit_event(Event::CounterIncremented { who, new_value });
            Ok(())
        }

        #[pallet::call_index(1)]
        #[pallet::weight(T::WeightInfo::decrement())]
        pub fn decrement(origin: OriginFor<T>) -> DispatchResult {
            let who = ensure_signed(origin)?;
            let current = Counter::<T>::get(&who);
            let new_value = current.checked_sub(1).ok_or(Error::<T>::CounterUnderflow)?;
            Counter::<T>::insert(&who, new_value);
            Self::deposit_event(Event::CounterDecremented { who, new_value });
            Ok(())
        }

        #[pallet::call_index(2)]
        #[pallet::weight(T::WeightInfo::reset_counter())]
        pub fn reset_counter(origin: OriginFor<T>) -> DispatchResult {
            let who = ensure_signed(origin)?;
            Counter::<T>::remove(&who);
            Self::deposit_event(Event::CounterReset { who });
            Ok(())
        }
    }
}

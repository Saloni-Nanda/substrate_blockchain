//! Benchmarking setup for pallet-counter
#![cfg(feature = "runtime-benchmarks")]

use super::*;
use frame_benchmarking::v2::*;
use frame_system::RawOrigin;

#[benchmarks]
mod benchmarks {
	use super::*;

	#[benchmark]
	fn increment() {
		let caller: T::AccountId = whitelisted_caller();

		#[extrinsic_call]
		increment(RawOrigin::Signed(caller.clone()));

		assert_eq!(Counter::<T>::get(&caller), 1);
	}

	#[benchmark]
	fn decrement() {
		let caller: T::AccountId = whitelisted_caller();
		Counter::<T>::insert(&caller, 10u32);

		#[extrinsic_call]
		decrement(RawOrigin::Signed(caller.clone()));

		assert_eq!(Counter::<T>::get(&caller), 9);
	}

	#[benchmark]
	fn reset_counter() {
		let caller: T::AccountId = whitelisted_caller();
		Counter::<T>::insert(&caller, 100u32);

		#[extrinsic_call]
		reset_counter(RawOrigin::Signed(caller.clone()));

		assert_eq!(Counter::<T>::get(&caller), 0);
	}

	impl_benchmark_test_suite!(Pallet, crate::mock::new_test_ext(), crate::mock::Test);
}
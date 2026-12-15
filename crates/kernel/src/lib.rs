//! The architecture-independent kernel logic, in safe code. Empty until the first kernel
//! feature lands.
#![no_std]
#![forbid(unsafe_code)]
#![doc(test(attr(forbid(unsafe_code))))]

// The edge to `abi` is declared before any code uses it.
use abi as _;

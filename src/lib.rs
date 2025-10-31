//! Arkworks - Circom Compatibility layer
//!
//! Provides bindings to Circom's R1CS, for Groth16 Proof and Witness generation in Rust.
#[cfg(feature = "zkp")]
mod witness;
#[cfg(feature = "zkp")]
pub use witness::{Wasm, WitnessCalculator};

#[cfg(any(feature = "zkp", feature = "r1cs_file"))]
pub mod circom;
#[cfg(feature = "zkp")]
pub use circom::{CircomBuilder, CircomCircuit, CircomConfig, CircomReduction};

#[cfg(feature = "ethereum")]
pub mod ethereum;

#[cfg(feature = "zkp")]
mod zkey;
#[cfg(feature = "zkp")]
pub use zkey::read_zkey;

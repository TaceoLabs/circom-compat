#[cfg(feature = "r1cs_file")]
pub mod r1cs_reader;
#[cfg(feature = "r1cs_file")]
pub use r1cs_reader::{R1CSFile, R1CS};

#[cfg(feature = "zkp")]
mod circuit;
#[cfg(feature = "zkp")]
pub use circuit::CircomCircuit;

#[cfg(feature = "zkp")]
mod builder;
#[cfg(feature = "zkp")]
pub use builder::{CircomBuilder, CircomConfig};

#[cfg(feature = "zkp")]
mod qap;
#[cfg(feature = "zkp")]
pub use qap::CircomReduction;

#[cfg(any(feature = "zkp", feature = "r1cs_file"))]
pub type Constraints<F> = (ConstraintVec<F>, ConstraintVec<F>, ConstraintVec<F>);
#[cfg(any(feature = "zkp", feature = "r1cs_file"))]
pub type ConstraintVec<F> = Vec<(usize, F)>;

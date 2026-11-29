//! Tree inference. Knows nothing about time or the slider.

pub mod compare;
pub mod distance;
pub mod error;
pub mod likelihood;
pub mod model;
pub mod nj;

pub use error::PhyloError;
pub use model::{Jc69, SubstitutionModel};

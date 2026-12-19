//! Plenty Camera's engine (design handover 1.0.0): everything Camera decides that doesn't need the phone, tested on
//! the computer. The screens (`crates/app`) and the camera itself (Plenty Core's shell) use it.

pub mod caps;
pub mod codes;
pub mod data;
pub mod exif;
pub mod lenses;
pub mod meter;
pub mod names;
pub mod pictures;
pub mod plan;
pub mod pro;
pub mod settings;
pub mod visit;

#![doc = include_str!("../README.md")]

#[cfg(feature = "assets")]
#[doc(inline)]
pub use velum_assets as assets;

#[cfg(feature = "entity")]
#[doc(inline)]
pub use velum_entity as entity;

#[cfg(feature = "fluent")]
#[doc(inline)]
pub use velum_fluent as fluent;

#[cfg(feature = "lace")]
#[doc(inline)]
pub use velum_lace as lace;

#[cfg(feature = "wgpu")]
#[doc(inline)]
pub use velum_wgpu as wgpu;

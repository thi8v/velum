#![doc = include_str!("../../../README.md")]

#[doc(inline)]
pub use velum_core as core;

#[cfg(feature = "wgpu-backend")]
#[doc(inline)]
pub use velum_wgpu as wgpu;

#[cfg(feature = "lace")]
#[doc(inline)]
pub use velum_lace as lace;

#[cfg(feature = "assets")]
#[doc(inline)]
pub use velum_assets as assets;

#[cfg(feature = "fluent")]
#[doc(inline)]
pub use velum_fluent as fluent;

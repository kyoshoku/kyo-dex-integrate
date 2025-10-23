//! DEX adapters for different protocols

pub mod common;
pub mod humidifi;
pub mod tessera;
pub mod solfi;
pub mod zerofi;

// Re-export the swap functions for easy access
pub use humidifi::swap as humidifi_swap;
pub use tessera::swap as tessera_swap;
pub use solfi::{swap as solfi_swap, swap_v2 as solfi_swap_v2};
pub use zerofi::swap as zerofi_swap;

// Re-export common types
pub use common::{DexProcessor, before_check, invoke_process};

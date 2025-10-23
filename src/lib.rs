//! # Kyo DEX Integration Library
//! 
//! A comprehensive Solana DEX integration library supporting multiple DEX protocols:
//! - Humidify
//! - TesseraV
//! - Solfi (v1 and v2)
//! - ZeroFi
//! 
//! This library provides a unified interface for executing swap transactions across
//! different DEX protocols on Solana.

pub mod adapters;
pub mod error;
pub mod client;
pub mod types;

// Re-export commonly used types and functions
pub use client::SwapClient;
pub use error::{DexError, Result};
pub use types::{SwapParams, SwapResult, DexType};

// Program IDs for different DEX protocols
pub mod program_ids {
    use solana_program::pubkey::Pubkey;
    
    // Humidify program ID
    pub const HUMIDIFI_PROGRAM_ID: &str = "9H6tua7jkLhdm3w8BvgpTn5LZNU7g4ZynDmCiNN3q6Rp";
    
    // TesseraV program ID  
    pub const TESSERA_PROGRAM_ID: &str = "TessVdML9pBGgG9yGks7o4HewRaXVAMuoVj4x83GLQH";
    
    // Solfi program IDs
    pub const SOLFI_PROGRAM_ID: &str = "SoLFiHG9TfgtdUXUjWAxi3LtvYuFyDLVhBWxdMZxyCe";
    pub const SOLFI_V2_PROGRAM_ID: &str = "SV2EYYJyRz2YhfXwXnhNAevDEui5Q6yrfyo13WtupPF";
    
    // ZeroFi program ID
    pub const ZEROFI_PROGRAM_ID: &str = "ZERor4xhbUycZ6gb9ntrhqscUcZmAbQDjEAtCf4hbZY";
    
    // Helper functions to get program IDs as Pubkey
    pub fn humidifi_program() -> Pubkey {
        HUMIDIFI_PROGRAM_ID.parse().expect("Invalid Humidify program ID")
    }
    
    pub fn tessera_program() -> Pubkey {
        TESSERA_PROGRAM_ID.parse().expect("Invalid TesseraV program ID")
    }
    
    pub fn solfi_program() -> Pubkey {
        SOLFI_PROGRAM_ID.parse().expect("Invalid Solfi program ID")
    }
    
    pub fn solfi_v2_program() -> Pubkey {
        SOLFI_V2_PROGRAM_ID.parse().expect("Invalid Solfi V2 program ID")
    }
    
    pub fn zerofi_program() -> Pubkey {
        ZEROFI_PROGRAM_ID.parse().expect("Invalid ZeroFi program ID")
    }
}

// Constants for instruction selectors and data keys
pub const HUMIDIFI_SWAP_SELECTOR: u8 = 0x4;
pub const TESSERA_SWAP_SELECTOR: &[u8] = &[16];
pub const HUMIDIFI_IX_DATA_KEY: u64 = 0x3AFF2FFFE2BAEBC3;

// Common types used across the library
#[derive(Debug, Clone)]
pub struct HopAccounts {
    pub from_account: solana_program::pubkey::Pubkey,
    pub to_account: solana_program::pubkey::Pubkey,
    pub last_to_account: solana_program::pubkey::Pubkey,
}

impl Default for HopAccounts {
    fn default() -> Self {
        Self {
            from_account: solana_program::pubkey::Pubkey::default(),
            to_account: solana_program::pubkey::Pubkey::default(),
            last_to_account: solana_program::pubkey::Pubkey::default(),
        }
    }
}

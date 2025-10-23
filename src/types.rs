//! Common types used across the DEX integration library

use solana_program::pubkey::Pubkey;
use serde::{Deserialize, Serialize};

/// Supported DEX types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
pub enum DexType {
    Humidify,
    TesseraV,
    Solfi,
    SolfiV2,
    ZeroFi,
}

impl DexType {
    /// Get the program ID for this DEX type
    pub fn program_id(&self) -> Pubkey {
        use crate::program_ids::*;
        match self {
            DexType::Humidify => humidifi_program(),
            DexType::TesseraV => tessera_program(),
            DexType::Solfi => solfi_program(),
            DexType::SolfiV2 => solfi_v2_program(),
            DexType::ZeroFi => zerofi_program(),
        }
    }
}

/// Parameters for a swap operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapParams {
    /// Amount of input tokens to swap
    pub amount_in: u64,
    /// Minimum amount of output tokens expected (for slippage protection)
    pub min_amount_out: u64,
    /// Slippage tolerance in basis points (e.g., 50 = 0.5%)
    pub slippage_tolerance_bps: u16,
    /// Whether this is a multi-hop swap
    pub is_multi_hop: bool,
    /// Maximum number of hops for multi-hop swaps
    pub max_hops: usize,
}

impl Default for SwapParams {
    fn default() -> Self {
        Self {
            amount_in: 0,
            min_amount_out: 0,
            slippage_tolerance_bps: 50, // 0.5% default slippage
            is_multi_hop: false,
            max_hops: 3,
        }
    }
}

/// Result of a swap operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapResult {
    /// Amount of tokens received from the swap
    pub amount_out: u64,
    /// Price impact of the swap (in basis points)
    pub price_impact_bps: u16,
    /// Fees paid for the swap
    pub fees_paid: u64,
    /// DEX used for the swap
    pub dex_used: DexType,
    /// Transaction signature
    pub signature: Option<String>,
}

/// Configuration for a DEX pool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolConfig {
    /// Pool address
    pub pool_address: Pubkey,
    /// Base token mint
    pub base_mint: Pubkey,
    /// Quote token mint
    pub quote_mint: Pubkey,
    /// Pool type
    pub pool_type: DexType,
    /// Whether the pool is active
    pub is_active: bool,
    /// Pool fee in basis points
    pub fee_bps: u16,
}

/// Token information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenInfo {
    /// Token mint address
    pub mint: Pubkey,
    /// Token symbol
    pub symbol: String,
    /// Token name
    pub name: String,
    /// Token decimals
    pub decimals: u8,
    /// Token logo URI
    pub logo_uri: Option<String>,
}

/// Route for multi-hop swaps
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapRoute {
    /// Path of tokens for the swap
    pub path: Vec<Pubkey>,
    /// DEXes to use for each hop
    pub dexes: Vec<DexType>,
    /// Expected amounts for each hop
    pub amounts: Vec<u64>,
    /// Total expected output
    pub total_amount_out: u64,
}

impl SwapRoute {
    /// Create a new swap route
    pub fn new(path: Vec<Pubkey>, dexes: Vec<DexType>) -> Self {
        Self {
            path,
            dexes,
            amounts: Vec::new(),
            total_amount_out: 0,
        }
    }

    /// Validate that the route is properly configured
    pub fn is_valid(&self) -> bool {
        self.path.len() >= 2
            && self.dexes.len() == self.path.len() - 1
            && self.amounts.len() == self.path.len()
    }
}

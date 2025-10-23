//! Error handling for the Kyo DEX Integration library

use thiserror::Error;

/// Custom error types for DEX operations
#[derive(Error, Debug)]
pub enum DexError {
    #[error("Invalid program ID")]
    InvalidProgramId,
    
    #[error("Invalid accounts length: expected {expected}, got {actual}")]
    InvalidAccountsLength { expected: usize, actual: usize },
    
    #[error("Invalid token mint")]
    InvalidTokenMint,
    
    #[error("Amount out must be greater than zero")]
    AmountOutMustBeGreaterThanZero,
    
    #[error("Insufficient liquidity")]
    InsufficientLiquidity,
    
    #[error("Slippage tolerance exceeded")]
    SlippageToleranceExceeded,
    
    #[error("Invalid swap direction")]
    InvalidSwapDirection,
    
    #[error("Pool not found")]
    PoolNotFound,
    
    #[error("Invalid pool state")]
    InvalidPoolState,
    
    #[error("Transaction failed: {message}")]
    TransactionFailed { message: String },
    
    #[error("RPC error: {message}")]
    RpcError { message: String },
    
    #[error("Serialization error: {0}")]
    SerializationError(String),
    
    #[error("Anchor error: {0}")]
    AnchorError(#[from] anchor_lang::error::Error),
    
    #[error("Solana error: {0}")]
    SolanaError(#[from] solana_sdk::program_error::ProgramError),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("HTTP error: {0}")]
    HttpError(#[from] reqwest::Error),
    
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),
    
    #[error("Generic error: {0}")]
    Generic(#[from] anyhow::Error),
}

/// Result type alias for DEX operations
pub type Result<T> = std::result::Result<T, DexError>;

// Custom ErrorCode enum for compatibility with Anchor
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    InvalidProgramId,
    InvalidAccountsLength,
    InvalidTokenMint,
    AmountOutMustBeGreaterThanZero,
}

// Simplified error handling - remove problematic ErrorCode implementations
impl From<ErrorCode> for anchor_lang::error::Error {
    fn from(_code: ErrorCode) -> Self {
        anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::InvalidProgramId)
    }
}

impl From<DexError> for anchor_lang::error::Error {
    fn from(_err: DexError) -> Self {
        anchor_lang::error::Error::from(anchor_lang::error::ErrorCode::InvalidProgramId)
    }
}

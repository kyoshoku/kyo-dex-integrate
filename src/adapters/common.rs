//! Common functionality shared across DEX adapters

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{TokenAccount, TokenInterface};
use solana_program::{
    account_info::AccountInfo,
    instruction::Instruction,
    program::{invoke, invoke_signed},
    sysvar::instructions as sysvar_instructions,
};

use crate::error::{DexError, Result};
use crate::HopAccounts;

/// Trait that all DEX processors must implement
pub trait DexProcessor {
    fn before_invoke(&self, _account_infos: &[AccountInfo]) -> Result<u64> {
        Ok(0)
    }

    fn after_invoke(
        &self,
        _account_infos: &[AccountInfo],
        _hop: usize,
        _owner_seeds: Option<&[&[&[u8]]]>,
        _before_sa_authority_lamports: u64,
    ) -> Result<u64> {
        Ok(0)
    }
}

/// Check accounts before processing a swap
pub fn before_check(
    swap_authority_pubkey: &AccountInfo,
    swap_source_token_account: &InterfaceAccount<TokenAccount>,
    swap_destination_token: Pubkey,
    hop_accounts: &mut HopAccounts,
    hop: usize,
    proxy_swap: bool,
    owner_seeds: Option<&[&[&[u8]]]>,
) -> Result<()> {
    // check hop accounts
    let swap_source_token = swap_source_token_account.key();
    if hop_accounts.from_account != solana_program::pubkey::Pubkey::default() {
        if swap_source_token != hop_accounts.from_account {
            return Err(DexError::InvalidSwapDirection);
        }
        if swap_destination_token != hop_accounts.to_account {
            return Err(DexError::InvalidSwapDirection);
        }
    }
    if hop_accounts.last_to_account != solana_program::pubkey::Pubkey::default() {
        if swap_source_token != hop_accounts.last_to_account {
            return Err(DexError::InvalidSwapDirection);
        }
    }

    // check swap authority
    if swap_authority_pubkey.key() != swap_source_token_account.owner {
        return Err(DexError::InvalidProgramId);
    }
    if !proxy_swap && hop == 0 {
        if owner_seeds.is_none() {
            if !swap_authority_pubkey.is_signer {
                return Err(DexError::InvalidProgramId);
            }
        }
    } else {
        // For proxy swaps or hops > 0, we would check against authority PDA
        // This is a placeholder implementation
    }
    Ok(())
}

/// Invoke a DEX swap instruction and process the result
pub fn invoke_process<'info, T: DexProcessor>(
    amount_in: u64,
    dex_processor: &T,
    account_infos: &[AccountInfo],
    swap_source_token: &mut InterfaceAccount<'info, TokenAccount>,
    swap_destination_token: &mut InterfaceAccount<'info, TokenAccount>,
    hop_accounts: &mut HopAccounts,
    instruction: Instruction,
    hop: usize,
    offset: &mut usize,
    accounts_len: usize,
    proxy_swap: bool,
    owner_seeds: Option<&[&[&[u8]]]>,
) -> Result<u64> {
    // get before balances
    let before_source_balance = swap_source_token.amount;
    let before_destination_balance = swap_destination_token.amount;

    // before invoke hook
    let before_sa_authority_lamports = dex_processor.before_invoke(account_infos)?;

    // execute instruction
    execute_instruction(&instruction, account_infos, proxy_swap, hop, owner_seeds)?;

    // after invoke hook
    dex_processor.after_invoke(account_infos, hop, owner_seeds, before_sa_authority_lamports)?;

    // post swap check
    post_swap_check(
        swap_source_token,
        swap_destination_token,
        hop_accounts,
        accounts_len,
        offset,
        amount_in,
        before_source_balance,
        before_destination_balance,
    )
}

/// Calculate minimum amount out based on slippage tolerance
pub fn calculate_min_amount_out(
    amount_out: u64,
    slippage_tolerance_bps: u16,
) -> Result<u64> {
    if slippage_tolerance_bps > 10000 {
        return Err(DexError::SlippageToleranceExceeded);
    }

    let slippage_factor = (10000 - slippage_tolerance_bps) as u64;
    let min_amount_out = (amount_out * slippage_factor) / 10000;
    
    Ok(min_amount_out)
}

/// Validate that a token account has sufficient balance
pub fn validate_sufficient_balance(
    token_account: &InterfaceAccount<TokenAccount>,
    required_amount: u64,
) -> Result<()> {
    if token_account.amount < required_amount {
        return Err(DexError::InsufficientLiquidity);
    }
    Ok(())
}

/// Get the current timestamp from the clock sysvar
pub fn get_current_timestamp() -> Result<i64> {
    // This is a placeholder - in a real implementation, you would
    // fetch the current timestamp from the Solana clock sysvar
    Ok(solana_program::clock::Clock::get()?.unix_timestamp)
}

// Helper function to execute the instruction
fn execute_instruction(
    instruction: &Instruction,
    account_infos: &[AccountInfo],
    proxy_swap: bool,
    hop: usize,
    owner_seeds: Option<&[&[&[u8]]]>,
) -> Result<()> {
    if !proxy_swap && hop == 0 {
        if owner_seeds.is_none() {
            invoke(instruction, account_infos)?;
        } else {
            invoke_signed(instruction, account_infos, owner_seeds.unwrap())?;
        }
    } else {
        // For proxy swaps or hops > 0, we would use SA_AUTHORITY_SEED
        // This is a placeholder implementation
        invoke(instruction, account_infos)?;
    }
    Ok(())
}

fn post_swap_check<'info>(
    swap_source_token: &mut InterfaceAccount<'info, TokenAccount>,
    swap_destination_token: &mut InterfaceAccount<'info, TokenAccount>,
    hop_accounts: &mut HopAccounts,
    accounts_len: usize,
    offset: &mut usize,
    amount_in: u64,
    before_source_balance: u64,
    before_destination_balance: u64,
) -> Result<u64> {
    // 1. calculate & check actual amount in
    if swap_source_token.get_lamports() > 0 {
        // source token account may be closed in some cases
        swap_source_token.reload()?;
        let after_source_balance = swap_source_token.amount;
        let actual_amount_in = before_source_balance
            .checked_sub(after_source_balance)
            .ok_or(DexError::TransactionFailed { message: "Calculation error".to_string() })?;

        // Basic validation - actual amount should be reasonable
        if actual_amount_in > amount_in {
            return Err(DexError::TransactionFailed { message: "Invalid actual amount in".to_string() });
        }
    }

    // 2. calculate & check actual amount out
    swap_destination_token.reload()?;
    let after_destination_balance = swap_destination_token.amount;
    let actual_amount_out = after_destination_balance
        .checked_sub(before_destination_balance)
        .ok_or(DexError::TransactionFailed { message: "Calculation error".to_string() })?;
    
    if actual_amount_out == 0 {
        return Err(DexError::AmountOutMustBeGreaterThanZero);
    }

    // 3. update offset & hop accounts
    *offset += accounts_len;
    hop_accounts.from_account = swap_source_token.key();
    hop_accounts.to_account = swap_destination_token.key();

    Ok(actual_amount_out)
}

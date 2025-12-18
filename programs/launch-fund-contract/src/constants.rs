// ============================================================================
// CONSTANTS
// ============================================================================
// This module contains all program constants including the Market-Maker
// program ID for CPI verification.
// ============================================================================

use anchor_lang::prelude::*;

// ============================================================================
// IMPORTANT: UPDATE BEFORE DEPLOYMENT
// ============================================================================
// This is a placeholder for the Market-Maker program ID.
// Replace with the actual deployed Market-Maker program address before
// deploying the Launch Fund program to mainnet.
//
// The Market-Maker program must implement the `receive_launch` instruction
// as specified in the CPI interface section of the specification.
// ============================================================================
pub const MARKET_MAKER_PROGRAM_ID: Pubkey = pubkey!("B9aFhh4WRw5SHJJNwZxPiF745fkSGuxcAHxwqdzrnbGs");

// ============================================================================
// FEE CONSTANTS
// ============================================================================

/// Arbiter fee in basis points (0.5% = 50 bps)
/// This fee is charged when the arbiter intervenes in disputes
pub const ARBITER_FEE_BPS: u16 = 50;

/// Platform's share of withdrawal fees (60%)
pub const PLATFORM_FEE_SHARE_PERCENT: u8 = 60;

/// Fund's share of withdrawal fees (40%) - stays in vault for remaining contributors
pub const FUND_FEE_SHARE_PERCENT: u8 = 40;

/// Maximum withdrawal fee in basis points (50% = 5000 bps)
/// Capped at 50% to prevent rug-pull scenarios where contributors cannot withdraw
pub const MAX_WITHDRAWAL_FEE_BPS: u16 = 5_000;

/// Basis points denominator (10000 = 100%)
pub const BPS_DENOMINATOR: u16 = 10_000;

// ============================================================================
// PROTOCOL FEES
// ============================================================================

/// Fee charged when creating a new Launch Fund (0.02 SOL)
pub const FUND_CREATION_FEE: u64 = 20_000_000;

/// Fee charged when a new contributor joins a fund (0.002 SOL)
pub const CONTRIBUTOR_CREATION_FEE: u64 = 2_000_000;

/// Minimum deposit amount (0.0001 SOL = 100,000 lamports)
/// Prevents dust attacks and griefing via many small contributor accounts
pub const MIN_DEPOSIT_AMOUNT: u64 = 100_000;

// ============================================================================
// STRING LENGTH LIMITS
// ============================================================================

/// Maximum length for project name
pub const MAX_PROJECT_NAME_LEN: usize = 32;

/// Maximum length for project description
pub const MAX_DESCRIPTION_LEN: usize = 256;

/// Maximum length for platform URL
pub const MAX_PLATFORM_URL_LEN: usize = 128;

/// Maximum length for token symbol
pub const MAX_TOKEN_SYMBOL_LEN: usize = 10;

/// Maximum length for token name
pub const MAX_TOKEN_NAME_LEN: usize = 32;

/// Maximum length for metadata URI
pub const MAX_METADATA_URI_LEN: usize = 128;

/// Maximum deadline days for marketcap fallback (365 days = ~1 year)
pub const MAX_DEADLINE_DAYS: u16 = 365;

// ============================================================================
// PDA SEEDS
// ============================================================================

pub const LAUNCH_FUND_SEED: &[u8] = b"launch_fund";
pub const VAULT_SEED: &[u8] = b"vault";
pub const CONTRIBUTOR_SEED: &[u8] = b"contributor";
pub const WITHDRAWAL_SEED: &[u8] = b"withdrawal";

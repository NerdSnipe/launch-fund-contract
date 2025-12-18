// ============================================================================
// CONSTANTS
// ============================================================================
// This module contains all program constants including the Launch Fund
// program ID for CPI verification.
// ============================================================================

use anchor_lang::prelude::*;

// ============================================================================
// LAUNCH FUND PROGRAM ID (for CPI verification)
// ============================================================================
// This is the authorized Launch Fund program that can call receive_launch.
// Only this program can initialize new market maker instances.
// ============================================================================
pub const LAUNCH_FUND_PROGRAM_ID: Pubkey = pubkey!("HV2Z2EnfACNbQtDLrFxDdxRPN4cNtrhbyYaLuSxcFPAx");

// ============================================================================
// TOKEN CONSTANTS
// ============================================================================

/// Default token decimals for created tokens
pub const TOKEN_DECIMALS: u8 = 9;

/// Percentage of tokens allocated to contributors (in basis points)
/// e.g., 8000 = 80% to contributors, 20% for liquidity
pub const CONTRIBUTOR_ALLOCATION_BPS: u16 = 8000;

/// Percentage of tokens allocated to liquidity pool (in basis points)
pub const LIQUIDITY_ALLOCATION_BPS: u16 = 2000;

/// Basis points denominator (10000 = 100%)
pub const BPS_DENOMINATOR: u16 = 10_000;

// ============================================================================
// STRING LENGTH LIMITS (matching Launch Fund)
// ============================================================================

/// Maximum length for token symbol
pub const MAX_TOKEN_SYMBOL_LEN: usize = 10;

/// Maximum length for token name
pub const MAX_TOKEN_NAME_LEN: usize = 32;

/// Maximum length for metadata URI
pub const MAX_METADATA_URI_LEN: usize = 128;

/// Maximum number of contributors per launch
/// This is a practical limit for account size
pub const MAX_CONTRIBUTORS: usize = 100;

// ============================================================================
// PDA SEEDS
// ============================================================================

pub const MARKET_MAKER_SEED: &[u8] = b"market_maker";
pub const VAULT_SEED: &[u8] = b"vault";
pub const DISTRIBUTION_VAULT_SEED: &[u8] = b"distribution_vault";
pub const CONTRIBUTOR_RECORD_SEED: &[u8] = b"contributor_record";
pub const ALLOCATION_SEED: &[u8] = b"allocation";

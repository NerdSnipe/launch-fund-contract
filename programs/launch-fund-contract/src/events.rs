// ============================================================================
// EVENTS
// ============================================================================
// This module contains all event structs emitted by the Launch Fund program.
// Events are indexed by services like QuickNode Streams for off-chain tracking.
//
// All state changes emit an event to ensure complete audit trail.
// ============================================================================

use anchor_lang::prelude::*;

// ============================================================================
// FUND LIFECYCLE EVENTS
// ============================================================================

/// Emitted when a new Launch Fund is created
#[event]
pub struct FundCreated {
    pub fund: Pubkey,
    pub creator: Pubkey,
    pub project_name: String,
    pub initial_deposit: u64,
    pub withdrawal_fee_bps: u16,
    pub arbiter: Pubkey,
    pub platform_fee_wallet: Pubkey,
    pub protocol_fee: u64,
    pub timestamp: i64,
}

/// Emitted when the fund is paused by arbiter
#[event]
pub struct FundPaused {
    pub fund: Pubkey,
    pub paused_by: Pubkey,
    pub timestamp: i64,
}

/// Emitted when the fund is unpaused by arbiter
#[event]
pub struct FundUnpaused {
    pub fund: Pubkey,
    pub unpaused_by: Pubkey,
    pub timestamp: i64,
}

/// Emitted when the fund is successfully launched to Market-Maker
#[event]
pub struct FundLaunched {
    pub fund: Pubkey,
    pub token_symbol: String,
    pub token_name: String,
    pub amount_transferred: u64,
    pub launched_by: Pubkey,
    pub contributor_count: u32,
    pub market_maker_program: Pubkey,
    pub timestamp: i64,
}

/// Emitted when refund process is initiated
#[event]
pub struct RefundInitiated {
    pub fund: Pubkey,
    pub initiated_by: Pubkey,
    pub total_to_refund: u64,
    pub contributor_count: u32,
    pub timestamp: i64,
}

/// Emitted when a contributor claims their refund
#[event]
pub struct RefundClaimed {
    pub fund: Pubkey,
    pub contributor: Pubkey,
    pub amount: u64,
    pub remaining_contributors: u32,
    pub timestamp: i64,
}

/// Emitted when all contributors have claimed refunds
#[event]
pub struct FundFullyRefunded {
    pub fund: Pubkey,
    pub total_refunded: u64,
    pub timestamp: i64,
}

// ============================================================================
// DEPOSIT EVENTS
// ============================================================================

/// Emitted when a deposit is made to the fund
#[event]
pub struct DepositMade {
    pub fund: Pubkey,
    pub depositor: Pubkey,
    pub amount: u64,
    pub new_total_contribution: u64,
    pub fund_total: u64,
    pub is_new_contributor: bool,
    pub protocol_fee: u64,
    pub timestamp: i64,
}

// ============================================================================
// WITHDRAWAL EVENTS
// ============================================================================

/// Emitted when a withdrawal is requested
#[event]
pub struct WithdrawalRequested {
    pub fund: Pubkey,
    pub contributor: Pubkey,
    pub amount: u64,
    pub request_id: u64,
    pub timestamp: i64,
}

/// Emitted when a withdrawal request is cancelled by the contributor
#[event]
pub struct WithdrawalCancelled {
    pub fund: Pubkey,
    pub contributor: Pubkey,
    pub amount: u64,
    pub request_id: u64,
    pub timestamp: i64,
}

/// Emitted when a withdrawal is approved by majority holder
#[event]
pub struct WithdrawalApproved {
    pub fund: Pubkey,
    pub contributor: Pubkey,
    pub amount: u64,
    pub fee: u64,
    pub platform_fee: u64,
    pub fund_fee_retained: u64,
    pub payout: u64,
    pub approved_by: Pubkey,
    pub timestamp: i64,
}

/// Emitted when a withdrawal is denied by majority holder
#[event]
pub struct WithdrawalDenied {
    pub fund: Pubkey,
    pub contributor: Pubkey,
    pub amount: u64,
    pub denied_by: Pubkey,
    pub timestamp: i64,
}

// ============================================================================
// LAUNCH PARAMS EVENTS
// ============================================================================

/// Emitted when launch parameters are proposed
#[event]
pub struct LaunchParamsProposed {
    pub fund: Pubkey,
    pub token_symbol: String,
    pub token_name: String,
    pub target_marketcap_usd: u64,
    pub unlock_percentage_per_day_bps: u16,
    pub deadline_days: u16,
    pub proposed_by: Pubkey,
    pub timestamp: i64,
}

/// Emitted when launch parameters are approved
#[event]
pub struct LaunchParamsApproved {
    pub fund: Pubkey,
    pub token_symbol: String,
    pub token_name: String,
    pub proposed_by: Pubkey,
    pub approved_by: Pubkey,
    pub timestamp: i64,
}

/// Emitted when launch parameters are rejected
#[event]
pub struct LaunchParamsRejected {
    pub fund: Pubkey,
    pub token_symbol: String,
    pub rejected_by: Pubkey,
    pub timestamp: i64,
}

// ============================================================================
// GOVERNANCE EVENTS
// ============================================================================

/// Emitted when majority holder changes
#[event]
pub struct MajorityHolderChanged {
    pub fund: Pubkey,
    pub previous_holder: Pubkey,
    pub new_holder: Pubkey,
    pub new_holder_amount: u64,
    pub reason: String,  // "deposit", "withdrawal", "refund"
    pub timestamp: i64,
}

// ============================================================================
// ARBITER EVENTS
// ============================================================================

/// Emitted when arbiter approves a withdrawal (overriding denial)
#[event]
pub struct ArbiterWithdrawalApproved {
    pub fund: Pubkey,
    pub contributor: Pubkey,
    pub amount: u64,
    pub fee: u64,
    pub arbiter_fee: u64,
    pub payout: u64,
    pub arbiter: Pubkey,
    pub timestamp: i64,
}

/// Emitted when arbiter denies a withdrawal
#[event]
pub struct ArbiterWithdrawalDenied {
    pub fund: Pubkey,
    pub contributor: Pubkey,
    pub amount: u64,
    pub arbiter: Pubkey,
    pub timestamp: i64,
}

/// Emitted when arbiter forces refund initiation
#[event]
pub struct ArbiterForceRefundInitiated {
    pub fund: Pubkey,
    pub arbiter: Pubkey,
    pub total_to_refund: u64,
    pub arbiter_fee_applied: bool,
    pub timestamp: i64,
}

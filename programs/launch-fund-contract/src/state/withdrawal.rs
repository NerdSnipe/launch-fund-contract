// ============================================================================
// WITHDRAWAL REQUEST STATE
// ============================================================================
// This module contains the WithdrawalRequest account structure which tracks
// pending, approved, denied, or cancelled withdrawal requests.
// ============================================================================

use anchor_lang::prelude::*;
use crate::state::enums::WithdrawalStatus;

// ============================================================================
// WITHDRAWAL REQUEST (Separate PDA per request)
// ============================================================================
/// Represents a contributor's request to withdraw funds from the pool.
/// This is a PDA derived from [b"withdrawal", launch_fund, contributor, request_id].
///
/// Lifecycle:
/// 1. Created by contributor with status = Pending
/// 2. Resolved by majority holder (Approved/Denied) or cancelled by contributor
/// 3. If Approved: funds transferred, account closed
/// 4. If Denied: account remains for record, can be overridden by arbiter
/// 5. If Cancelled: account closed, rent returned to contributor
///
/// Security Notes:
/// - Only the contributor can cancel their own request
/// - Only majority holder or arbiter can approve/deny
/// - Arbiter can override a denial
// ============================================================================
#[account]
pub struct WithdrawalRequest {
    /// Bump seed for this request's PDA
    pub bump: u8,

    /// Reference to the parent LaunchFund
    pub fund: Pubkey,

    /// The contributor requesting withdrawal (their Contributor PDA)
    pub contributor: Pubkey,

    /// The contributor's wallet address (for verification)
    pub contributor_wallet: Pubkey,

    /// Amount requested to withdraw (in lamports)
    pub amount: u64,

    /// Current status of the request
    pub status: WithdrawalStatus,

    /// Unique identifier for this request (used in PDA derivation)
    pub request_id: u64,

    /// Timestamp when request was created
    pub created_at: i64,

    /// Timestamp when request was resolved (approved/denied/cancelled)
    pub resolved_at: Option<i64>,

    /// Who resolved the request (majority holder or arbiter)
    pub resolved_by: Option<Pubkey>,
}

impl WithdrawalRequest {
    /// Calculate the space required for a WithdrawalRequest account
    pub const SPACE: usize = 8 +  // discriminator
        1 +   // bump
        32 +  // fund
        32 +  // contributor
        32 +  // contributor_wallet
        8 +   // amount
        1 +   // status (enum - 1 byte)
        8 +   // request_id
        8 +   // created_at
        1 + 8 +   // resolved_at (Option<i64>)
        1 + 32;   // resolved_by (Option<Pubkey>)

    /// Returns true if this request can still be approved or denied
    pub fn is_pending(&self) -> bool {
        self.status == WithdrawalStatus::Pending
    }

    /// Returns true if this request was denied and can be overridden by arbiter
    pub fn is_denied(&self) -> bool {
        self.status == WithdrawalStatus::Denied
    }

    /// Returns true if this request belongs to the specified fund
    pub fn belongs_to_fund(&self, fund: &Pubkey) -> bool {
        self.fund == *fund
    }

    /// Returns true if this request was made by the specified wallet
    pub fn is_owned_by(&self, wallet: &Pubkey) -> bool {
        self.contributor_wallet == *wallet
    }

    /// Mark the request as approved
    pub fn approve(&mut self, resolver: Pubkey, timestamp: i64) {
        self.status = WithdrawalStatus::Approved;
        self.resolved_at = Some(timestamp);
        self.resolved_by = Some(resolver);
    }

    /// Mark the request as denied
    pub fn deny(&mut self, resolver: Pubkey, timestamp: i64) {
        self.status = WithdrawalStatus::Denied;
        self.resolved_at = Some(timestamp);
        self.resolved_by = Some(resolver);
    }

    /// Mark the request as cancelled
    pub fn cancel(&mut self, timestamp: i64) {
        self.status = WithdrawalStatus::Cancelled;
        self.resolved_at = Some(timestamp);
        // resolved_by remains None for cancellations (self-cancelled)
    }
}

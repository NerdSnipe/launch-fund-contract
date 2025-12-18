// ============================================================================
// ENUMS
// ============================================================================
// This module contains all enum types used throughout the Launch Fund program.
// ============================================================================

use anchor_lang::prelude::*;

// ============================================================================
// FUND STATUS
// ============================================================================
/// Represents the current lifecycle state of a Launch Fund.
///
/// State Transitions:
/// - Open -> Paused (arbiter only)
/// - Open -> Refunding (majority holder or arbiter)
/// - Open -> Locked (majority holder only, requires approved launch params)
/// - Paused -> Open (arbiter only)
/// - Paused -> Refunding (arbiter only)
/// - Refunding -> Refunded (automatic when all contributors claim)
/// - Locked and Refunded are terminal states
// ============================================================================
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FundStatus {
    /// Fund is active - deposits, withdrawal requests, and approvals allowed
    #[default]
    Open,

    /// Fund is paused by arbiter for investigation - only deposits allowed
    Paused,

    /// Refund process initiated - contributors can claim their funds
    Refunding,

    /// Fund has been sent to market-maker via CPI - terminal state
    Locked,

    /// All contributors have claimed refunds - terminal state
    Refunded,
}

impl FundStatus {
    /// Returns true if the fund is in a terminal state (no further actions possible)
    pub fn is_terminal(&self) -> bool {
        matches!(self, FundStatus::Locked | FundStatus::Refunded)
    }

    /// Returns true if deposits are allowed in this status
    pub fn allows_deposits(&self) -> bool {
        matches!(self, FundStatus::Open | FundStatus::Paused)
    }

    /// Returns true if withdrawal requests can be created
    pub fn allows_withdrawal_requests(&self) -> bool {
        matches!(self, FundStatus::Open)
    }

    /// Returns true if launch can be executed
    pub fn allows_launch(&self) -> bool {
        matches!(self, FundStatus::Open)
    }
}

// ============================================================================
// WITHDRAWAL STATUS
// ============================================================================
/// Represents the status of a withdrawal request.
// ============================================================================
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WithdrawalStatus {
    /// Awaiting approval from majority holder or arbiter
    #[default]
    Pending,

    /// Approved and funds transferred to contributor
    Approved,

    /// Denied by majority holder
    Denied,

    /// Cancelled by the requesting contributor
    Cancelled,
}

impl WithdrawalStatus {
    /// Returns true if the request can still be approved or denied
    pub fn is_actionable(&self) -> bool {
        matches!(self, WithdrawalStatus::Pending)
    }

    /// Returns true if the request has been resolved (approved, denied, or cancelled)
    pub fn is_resolved(&self) -> bool {
        !matches!(self, WithdrawalStatus::Pending)
    }
}

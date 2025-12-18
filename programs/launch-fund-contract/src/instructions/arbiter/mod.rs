// ============================================================================
// ARBITER INSTRUCTIONS MODULE
// ============================================================================
// This module exports all arbiter-related instruction handlers.
//
// The arbiter is a platform-controlled account with dispute resolution powers.
// Arbiter powers are intentionally LIMITED to protect contributors:
// - Can approve/deny withdrawals (override majority holder)
// - Can pause/unpause the fund
// - Can force refunds (returns funds to contributors only)
//
// The arbiter CANNOT:
// - Redirect funds to arbitrary addresses
// - Take funds for themselves
// - Launch the fund to Market-Maker (only majority holder can do this)
// - Set launch parameters (only creator/majority holder can propose/approve)
// ============================================================================

pub mod pause;
pub mod unpause;
pub mod approve_withdrawal;
pub mod deny_withdrawal;
pub mod force_refund;

pub use pause::*;
pub use unpause::*;
pub use approve_withdrawal::*;
pub use deny_withdrawal::*;
pub use force_refund::*;

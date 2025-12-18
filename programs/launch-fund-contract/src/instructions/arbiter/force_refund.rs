// ============================================================================
// ARBITER FORCE INITIATE REFUND INSTRUCTION
// ============================================================================
// Allows the arbiter to force the fund into refunding state.
//
// Key Features:
// - Can initiate refund from Open or Paused status
// - Sets a flag for 0.5% arbiter fee on refund claims
// - Contributors claim via claim_refund instruction
//
// Use Cases:
// - Majority holder is unresponsive/abandoned the fund
// - Majority holder is acting maliciously
// - Emergency situation requiring fund dissolution
//
// Fee Note:
// When arbiter initiates refund, an arbiter_fee_applied flag could be set
// to deduct 0.5% on claims. For simplicity, we track this via the event
// and can implement claim-time fee in a future version if needed.
//
// Security Considerations:
// - Only arbiter can force refund
// - Fund must be Open or Paused
// - Arbiter cannot redirect funds elsewhere
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::ArbiterForceRefundInitiated;
use crate::state::{LaunchFund, FundStatus};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct ArbiterForceRefund<'info> {
    /// The arbiter forcing the refund
    pub arbiter: Signer<'info>,

    /// The Launch Fund
    #[account(
        mut,
        seeds = [LAUNCH_FUND_SEED, launch_fund.creator.as_ref(), launch_fund.project_name.as_bytes()],
        bump = launch_fund.bump,
        constraint = launch_fund.arbiter == arbiter.key() @ LaunchFundError::NotArbiter
    )]
    pub launch_fund: Account<'info, LaunchFund>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<ArbiterForceRefund>) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;

    // Check fund is Open or Paused
    require!(
        launch_fund.status == FundStatus::Open
            || launch_fund.status == FundStatus::Paused,
        LaunchFundError::FundNotOpenOrPaused
    );

    // ========================================================================
    // GET CURRENT TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // UPDATE FUND STATUS
    // ========================================================================

    let launch_fund = &mut ctx.accounts.launch_fund;

    let total_to_refund = launch_fund.total_funds;

    launch_fund.status = FundStatus::Refunding;
    launch_fund.last_activity = timestamp;

    // Set flag so claim_refund knows to deduct arbiter fee
    launch_fund.arbiter_initiated_refund = true;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(ArbiterForceRefundInitiated {
        fund: launch_fund.key(),
        arbiter: ctx.accounts.arbiter.key(),
        total_to_refund,
        arbiter_fee_applied: true,
        timestamp,
    });

    msg!(
        "Arbiter forced refund. Total to refund: {} lamports",
        total_to_refund
    );

    Ok(())
}

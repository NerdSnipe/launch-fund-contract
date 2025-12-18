// ============================================================================
// ARBITER PAUSE FUND INSTRUCTION
// ============================================================================
// Allows the arbiter to pause a fund for investigation.
//
// Key Features:
// - Only deposits allowed while paused
// - All other actions frozen (withdrawals, launch, etc.)
// - Can be unpaused by arbiter
//
// Use Cases:
// - Investigation of suspicious activity
// - Dispute resolution
// - Emergency halt
//
// Security Considerations:
// - Only arbiter can pause
// - Fund must be in Open status
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::FundPaused;
use crate::state::{LaunchFund, FundStatus};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct ArbiterPauseFund<'info> {
    /// The arbiter pausing the fund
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

pub fn handler(ctx: Context<ArbiterPauseFund>) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;

    // Check fund is Open (can only pause an open fund)
    require!(
        launch_fund.status == FundStatus::Open,
        LaunchFundError::FundNotOpen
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
    launch_fund.status = FundStatus::Paused;
    launch_fund.last_activity = timestamp;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(FundPaused {
        fund: launch_fund.key(),
        paused_by: ctx.accounts.arbiter.key(),
        timestamp,
    });

    msg!(
        "Fund paused by arbiter {}",
        ctx.accounts.arbiter.key()
    );

    Ok(())
}

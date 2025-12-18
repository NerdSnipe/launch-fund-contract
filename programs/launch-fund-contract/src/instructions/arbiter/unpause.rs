// ============================================================================
// ARBITER UNPAUSE FUND INSTRUCTION
// ============================================================================
// Allows the arbiter to unpause a fund after investigation.
//
// Key Features:
// - Resumes normal fund operations
// - All actions allowed again
//
// Security Considerations:
// - Only arbiter can unpause
// - Fund must be in Paused status
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::FundUnpaused;
use crate::state::{LaunchFund, FundStatus};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct ArbiterUnpauseFund<'info> {
    /// The arbiter unpausing the fund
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

pub fn handler(ctx: Context<ArbiterUnpauseFund>) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;

    // Check fund is Paused
    require!(
        launch_fund.status == FundStatus::Paused,
        LaunchFundError::FundNotPaused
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
    launch_fund.status = FundStatus::Open;
    launch_fund.last_activity = timestamp;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(FundUnpaused {
        fund: launch_fund.key(),
        unpaused_by: ctx.accounts.arbiter.key(),
        timestamp,
    });

    msg!(
        "Fund unpaused by arbiter {}",
        ctx.accounts.arbiter.key()
    );

    Ok(())
}

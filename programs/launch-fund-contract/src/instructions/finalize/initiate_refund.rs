// ============================================================================
// INITIATE REFUND INSTRUCTION
// ============================================================================
// Allows the majority holder to initiate a refund process for all contributors.
//
// Key Features:
// - Changes fund status to Refunding
// - No fees are charged (majority holder-initiated refund)
// - Contributors must individually claim their refunds
//
// After Initiation:
// - Fund status = Refunding
// - Contributors can call claim_refund to get their funds back
// - Once all contributors claim, status becomes Refunded (terminal)
//
// Security Considerations:
// - Only majority holder can initiate
// - Fund must be in Open status
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::RefundInitiated;
use crate::state::{LaunchFund, FundStatus};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct InitiateRefund<'info> {
    /// The majority holder initiating the refund
    pub initiator: Signer<'info>,

    /// The Launch Fund
    #[account(
        mut,
        seeds = [LAUNCH_FUND_SEED, launch_fund.creator.as_ref(), launch_fund.project_name.as_bytes()],
        bump = launch_fund.bump,
        constraint = launch_fund.current_majority_holder == initiator.key() @ LaunchFundError::NotMajorityHolder
    )]
    pub launch_fund: Account<'info, LaunchFund>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<InitiateRefund>) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;

    // Check fund status is Open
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

    let total_to_refund = launch_fund.total_funds;
    let contributor_count = launch_fund.contributor_count;

    launch_fund.status = FundStatus::Refunding;
    launch_fund.last_activity = timestamp;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(RefundInitiated {
        fund: launch_fund.key(),
        initiated_by: ctx.accounts.initiator.key(),
        total_to_refund,
        contributor_count,
        timestamp,
    });

    msg!(
        "Refund initiated by majority holder. Total to refund: {} lamports to {} contributors",
        total_to_refund,
        contributor_count
    );

    Ok(())
}

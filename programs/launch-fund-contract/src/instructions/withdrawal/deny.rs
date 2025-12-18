// ============================================================================
// DENY WITHDRAWAL INSTRUCTION
// ============================================================================
// Allows the majority holder to deny a pending withdrawal request.
//
// Key Features:
// - Updates request status to Denied
// - Does NOT close the account (allows arbiter override)
// - Records who denied and when
//
// Note: The account is NOT closed so that:
// 1. The contributor can see their request was denied
// 2. The arbiter can override the denial if needed
// 3. There's an audit trail of the denial
//
// Security Considerations:
// - Only majority holder can deny
// - Fund must be in Open status
// - Request must be Pending
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::WithdrawalDenied;
use crate::state::{LaunchFund, WithdrawalRequest};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct DenyWithdrawal<'info> {
    /// The majority holder denying the withdrawal
    pub denier: Signer<'info>,

    /// The Launch Fund
    #[account(
        mut,
        seeds = [LAUNCH_FUND_SEED, launch_fund.creator.as_ref(), launch_fund.project_name.as_bytes()],
        bump = launch_fund.bump,
        constraint = launch_fund.current_majority_holder == denier.key() @ LaunchFundError::NotMajorityHolder
    )]
    pub launch_fund: Account<'info, LaunchFund>,

    /// The withdrawal request being denied (not closed - allows arbiter override)
    #[account(
        mut,
        seeds = [
            WITHDRAWAL_SEED,
            launch_fund.key().as_ref(),
            withdrawal_request.contributor.as_ref(),
            &withdrawal_request.request_id.to_le_bytes()
        ],
        bump = withdrawal_request.bump,
        constraint = withdrawal_request.fund == launch_fund.key() @ LaunchFundError::WithdrawalFundMismatch
    )]
    pub withdrawal_request: Account<'info, WithdrawalRequest>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<DenyWithdrawal>) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;

    // Check fund status
    require!(
        launch_fund.status.allows_withdrawal_requests(),
        LaunchFundError::FundNotOpen
    );

    // Check request is pending
    require!(
        ctx.accounts.withdrawal_request.is_pending(),
        LaunchFundError::RequestNotPending
    );

    // ========================================================================
    // GET CURRENT TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // UPDATE WITHDRAWAL REQUEST
    // ========================================================================

    let withdrawal_request = &mut ctx.accounts.withdrawal_request;
    withdrawal_request.deny(ctx.accounts.denier.key(), timestamp);

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(WithdrawalDenied {
        fund: ctx.accounts.launch_fund.key(),
        contributor: withdrawal_request.contributor_wallet,
        amount: withdrawal_request.amount,
        denied_by: ctx.accounts.denier.key(),
        timestamp,
    });

    msg!(
        "Withdrawal denied: {} lamports for contributor {}",
        withdrawal_request.amount,
        withdrawal_request.contributor_wallet
    );

    Ok(())
}

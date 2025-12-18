// ============================================================================
// CANCEL WITHDRAWAL REQUEST INSTRUCTION
// ============================================================================
// Allows a contributor to cancel their own pending withdrawal request.
//
// Key Features:
// - Only the original requester can cancel
// - Closes the request account and returns rent to contributor
// - Only pending requests can be cancelled
//
// Security Considerations:
// - Verifies signer matches the withdrawal request's contributor
// - Verifies request status is Pending
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::WithdrawalCancelled;
use crate::state::{LaunchFund, WithdrawalRequest};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct CancelWithdrawalRequest<'info> {
    /// The contributor cancelling their request (must be the original requester)
    #[account(mut)]
    pub contributor_wallet: Signer<'info>,

    /// The Launch Fund
    #[account(
        mut,
        seeds = [LAUNCH_FUND_SEED, launch_fund.creator.as_ref(), launch_fund.project_name.as_bytes()],
        bump = launch_fund.bump
    )]
    pub launch_fund: Account<'info, LaunchFund>,

    /// The withdrawal request to cancel (will be closed)
    #[account(
        mut,
        close = contributor_wallet,
        seeds = [
            WITHDRAWAL_SEED,
            launch_fund.key().as_ref(),
            withdrawal_request.contributor.as_ref(),
            &withdrawal_request.request_id.to_le_bytes()
        ],
        bump = withdrawal_request.bump,
        constraint = withdrawal_request.contributor_wallet == contributor_wallet.key() @ LaunchFundError::NotRequestOwner,
        constraint = withdrawal_request.fund == launch_fund.key() @ LaunchFundError::WithdrawalFundMismatch
    )]
    pub withdrawal_request: Account<'info, WithdrawalRequest>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<CancelWithdrawalRequest>) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let withdrawal_request = &ctx.accounts.withdrawal_request;

    // Check request is pending
    require!(
        withdrawal_request.is_pending(),
        LaunchFundError::RequestNotPending
    );

    // ========================================================================
    // GET CURRENT TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // Store values before account is closed
    let amount = withdrawal_request.amount;
    let request_id = withdrawal_request.request_id;
    let fund_key = ctx.accounts.launch_fund.key();
    let contributor_key = ctx.accounts.contributor_wallet.key();

    // ========================================================================
    // EMIT EVENT
    // ========================================================================
    // Note: Account will be closed by Anchor's `close` constraint after handler returns

    emit!(WithdrawalCancelled {
        fund: fund_key,
        contributor: contributor_key,
        amount,
        request_id,
        timestamp,
    });

    msg!(
        "Withdrawal request cancelled: {} lamports for contributor {}",
        amount,
        contributor_key
    );

    Ok(())
}

// ============================================================================
// ARBITER DENY WITHDRAWAL INSTRUCTION
// ============================================================================
// Allows the arbiter to deny a pending withdrawal request.
//
// Note: This is rarely used - typically the arbiter approves overrides.
// However, if an investigation reveals the withdrawal is suspicious,
// the arbiter may choose to deny it.
//
// Security Considerations:
// - Only arbiter can use this instruction
// - Request must be Pending
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::ArbiterWithdrawalDenied;
use crate::state::{LaunchFund, WithdrawalRequest};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct ArbiterDenyWithdrawal<'info> {
    /// The arbiter denying the withdrawal
    pub arbiter: Signer<'info>,

    /// The Launch Fund
    #[account(
        mut,
        seeds = [LAUNCH_FUND_SEED, launch_fund.creator.as_ref(), launch_fund.project_name.as_bytes()],
        bump = launch_fund.bump,
        constraint = launch_fund.arbiter == arbiter.key() @ LaunchFundError::NotArbiter
    )]
    pub launch_fund: Account<'info, LaunchFund>,

    /// The withdrawal request being denied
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

pub fn handler(ctx: Context<ArbiterDenyWithdrawal>) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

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
    withdrawal_request.deny(ctx.accounts.arbiter.key(), timestamp);

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(ArbiterWithdrawalDenied {
        fund: ctx.accounts.launch_fund.key(),
        contributor: withdrawal_request.contributor_wallet,
        amount: withdrawal_request.amount,
        arbiter: ctx.accounts.arbiter.key(),
        timestamp,
    });

    msg!(
        "Arbiter denied withdrawal: {} lamports for contributor {}",
        withdrawal_request.amount,
        withdrawal_request.contributor_wallet
    );

    Ok(())
}

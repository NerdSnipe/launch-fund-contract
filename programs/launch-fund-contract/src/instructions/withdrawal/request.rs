// ============================================================================
// REQUEST WITHDRAWAL INSTRUCTION
// ============================================================================
// Allows a contributor to request withdrawal of some or all of their funds.
//
// Key Features:
// - Creates a WithdrawalRequest PDA with Pending status
// - Supports partial withdrawals (any amount up to balance)
// - Request ID allows multiple pending requests per contributor
//
// Security Considerations:
// - Fund must be in Open status (not Paused, Locked, or Refunded)
// - Amount must be > 0 and <= contributor's balance
// - Only the contributor's wallet can request their own withdrawal
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::WithdrawalRequested;
use crate::state::{LaunchFund, Contributor, WithdrawalRequest, WithdrawalStatus};
use crate::utils::validation::validate_withdrawal_amount;

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
#[instruction(amount: u64, request_id: u64)]
pub struct RequestWithdrawal<'info> {
    /// The contributor requesting withdrawal
    #[account(mut)]
    pub contributor_wallet: Signer<'info>,

    /// The Launch Fund
    #[account(
        mut,
        seeds = [LAUNCH_FUND_SEED, launch_fund.creator.as_ref(), launch_fund.project_name.as_bytes()],
        bump = launch_fund.bump
    )]
    pub launch_fund: Account<'info, LaunchFund>,

    /// The contributor's record (verify ownership)
    #[account(
        seeds = [CONTRIBUTOR_SEED, launch_fund.key().as_ref(), contributor_wallet.key().as_ref()],
        bump = contributor.bump,
        constraint = contributor.wallet == contributor_wallet.key() @ LaunchFundError::ContributorWalletMismatch,
        constraint = contributor.fund == launch_fund.key() @ LaunchFundError::ContributorFundMismatch
    )]
    pub contributor: Account<'info, Contributor>,

    /// The new withdrawal request PDA
    #[account(
        init,
        payer = contributor_wallet,
        space = WithdrawalRequest::SPACE,
        seeds = [
            WITHDRAWAL_SEED,
            launch_fund.key().as_ref(),
            contributor.key().as_ref(),
            &request_id.to_le_bytes()
        ],
        bump
    )]
    pub withdrawal_request: Account<'info, WithdrawalRequest>,

    /// System program for account creation
    pub system_program: Program<'info, System>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(
    ctx: Context<RequestWithdrawal>,
    amount: u64,
    request_id: u64,
) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;

    // Check fund status allows withdrawal requests (Open only)
    require!(
        launch_fund.status.allows_withdrawal_requests(),
        LaunchFundError::FundNotOpen
    );

    // Validate withdrawal amount
    validate_withdrawal_amount(amount, ctx.accounts.contributor.amount)?;

    // ========================================================================
    // GET CURRENT TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // CREATE WITHDRAWAL REQUEST
    // ========================================================================

    let withdrawal_request = &mut ctx.accounts.withdrawal_request;

    withdrawal_request.bump = ctx.bumps.withdrawal_request;
    withdrawal_request.fund = launch_fund.key();
    withdrawal_request.contributor = ctx.accounts.contributor.key();
    withdrawal_request.contributor_wallet = ctx.accounts.contributor_wallet.key();
    withdrawal_request.amount = amount;
    withdrawal_request.status = WithdrawalStatus::Pending;
    withdrawal_request.request_id = request_id;
    withdrawal_request.created_at = timestamp;
    withdrawal_request.resolved_at = None;
    withdrawal_request.resolved_by = None;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(WithdrawalRequested {
        fund: launch_fund.key(),
        contributor: ctx.accounts.contributor_wallet.key(),
        amount,
        request_id,
        timestamp,
    });

    msg!(
        "Withdrawal request created: {} lamports for contributor {}",
        amount,
        ctx.accounts.contributor_wallet.key()
    );

    Ok(())
}

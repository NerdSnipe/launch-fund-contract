// ============================================================================
// ARBITER APPROVE WITHDRAWAL INSTRUCTION
// ============================================================================
// Allows the arbiter to approve a withdrawal request that was denied
// or is still pending.
//
// Key Features:
// - Overrides majority holder denial
// - Applies additional 0.5% arbiter fee (on top of regular withdrawal fee)
// - Transfers funds to contributor
//
// Fee Calculation:
// - Regular fee = amount * withdrawal_fee_bps / 10000
// - Arbiter fee = amount * ARBITER_FEE_BPS / 10000 (0.5%)
// - Platform receives: 60% of regular fee + arbiter fee
// - Fund retains: 40% of regular fee
// - Contributor receives: amount - regular fee - arbiter fee
//
// Security Considerations:
// - Only arbiter can use this instruction
// - Can approve Pending OR Denied requests (override)
// ============================================================================

use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::{ArbiterWithdrawalApproved, MajorityHolderChanged};
use crate::state::{LaunchFund, Contributor, WithdrawalRequest, WithdrawalStatus, FundStatus};
use crate::utils::majority_holder::update_majority_holder_after_withdrawal;

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct ArbiterApproveWithdrawal<'info> {
    /// The arbiter approving the withdrawal
    #[account(mut)]
    pub arbiter: Signer<'info>,

    /// The Launch Fund
    #[account(
        mut,
        seeds = [LAUNCH_FUND_SEED, launch_fund.creator.as_ref(), launch_fund.project_name.as_bytes()],
        bump = launch_fund.bump,
        constraint = launch_fund.arbiter == arbiter.key() @ LaunchFundError::NotArbiter
    )]
    pub launch_fund: Account<'info, LaunchFund>,

    /// The vault holding the funds
    /// CHECK: Vault PDA verified by seeds
    #[account(
        mut,
        seeds = [VAULT_SEED, launch_fund.key().as_ref()],
        bump = launch_fund.vault_bump
    )]
    pub vault: SystemAccount<'info>,

    /// The withdrawal request being approved
    #[account(
        mut,
        close = recipient,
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

    /// The contributor's record
    #[account(
        mut,
        seeds = [CONTRIBUTOR_SEED, launch_fund.key().as_ref(), withdrawal_request.contributor_wallet.as_ref()],
        bump = contributor.bump,
        constraint = contributor.fund == launch_fund.key() @ LaunchFundError::ContributorFundMismatch
    )]
    pub contributor: Account<'info, Contributor>,

    /// The wallet receiving the withdrawal
    /// CHECK: Must match the withdrawal request's contributor wallet
    #[account(
        mut,
        constraint = recipient.key() == withdrawal_request.contributor_wallet @ LaunchFundError::NotContributor
    )]
    pub recipient: UncheckedAccount<'info>,

    /// Platform fee wallet
    /// CHECK: Must match the fund's platform_fee_wallet
    #[account(
        mut,
        constraint = platform_fee_wallet.key() == launch_fund.platform_fee_wallet @ LaunchFundError::InvalidVault
    )]
    pub platform_fee_wallet: UncheckedAccount<'info>,

    /// Optional: New majority holder candidate
    pub potential_new_majority: Option<Account<'info, Contributor>>,

    /// System program
    pub system_program: Program<'info, System>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<ArbiterApproveWithdrawal>) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;

    // Check fund is not in a terminal state (Locked or Refunded)
    // Arbiter can only approve withdrawals when fund is Open or Paused
    require!(
        launch_fund.status == FundStatus::Open || launch_fund.status == FundStatus::Paused,
        LaunchFundError::FundTerminal
    );

    let withdrawal_request = &ctx.accounts.withdrawal_request;

    // Arbiter can approve Pending OR Denied requests
    require!(
        withdrawal_request.status == WithdrawalStatus::Pending
            || withdrawal_request.status == WithdrawalStatus::Denied,
        LaunchFundError::RequestNotPending
    );

    let amount = withdrawal_request.amount;

    // Verify contributor has sufficient balance
    require!(
        ctx.accounts.contributor.amount >= amount,
        LaunchFundError::InsufficientContributorBalance
    );

    // ========================================================================
    // CALCULATE FEES (including arbiter fee)
    // ========================================================================

    // Regular fee = amount * withdrawal_fee_bps / 10000
    let regular_fee = (amount as u128)
        .checked_mul(launch_fund.withdrawal_fee_bps as u128)
        .ok_or(LaunchFundError::Overflow)?
        .checked_div(BPS_DENOMINATOR as u128)
        .ok_or(LaunchFundError::DivisionByZero)? as u64;

    // Arbiter fee = amount * ARBITER_FEE_BPS / 10000
    let arbiter_fee = (amount as u128)
        .checked_mul(ARBITER_FEE_BPS as u128)
        .ok_or(LaunchFundError::Overflow)?
        .checked_div(BPS_DENOMINATOR as u128)
        .ok_or(LaunchFundError::DivisionByZero)? as u64;

    // Platform's share of regular fee (60%)
    let platform_share_of_regular = (regular_fee as u128)
        .checked_mul(PLATFORM_FEE_SHARE_PERCENT as u128)
        .ok_or(LaunchFundError::Overflow)?
        .checked_div(100)
        .ok_or(LaunchFundError::DivisionByZero)? as u64;

    // Fund's share of regular fee (40%) - stays in vault
    let _fund_fee = regular_fee
        .checked_sub(platform_share_of_regular)
        .ok_or(LaunchFundError::Underflow)?;

    // Total platform fee = platform share + arbiter fee
    let total_platform_fee = platform_share_of_regular
        .checked_add(arbiter_fee)
        .ok_or(LaunchFundError::Overflow)?;

    // Total fee deducted from contributor
    let total_fee = regular_fee
        .checked_add(arbiter_fee)
        .ok_or(LaunchFundError::Overflow)?;

    // Payout to contributor
    let payout = amount
        .checked_sub(total_fee)
        .ok_or(LaunchFundError::Underflow)?;

    // ========================================================================
    // GET CURRENT TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // UPDATE CONTRIBUTOR BALANCE
    // ========================================================================

    let contributor = &mut ctx.accounts.contributor;
    contributor.amount = contributor
        .amount
        .checked_sub(amount)
        .ok_or(LaunchFundError::Underflow)?;

    // ========================================================================
    // UPDATE LAUNCH FUND STATE
    // ========================================================================

    let launch_fund = &mut ctx.accounts.launch_fund;

    // Decrease total_funds by payout + total_platform_fee (fund_fee stays)
    let funds_leaving_vault = payout
        .checked_add(total_platform_fee)
        .ok_or(LaunchFundError::Overflow)?;

    launch_fund.total_funds = launch_fund
        .total_funds
        .checked_sub(funds_leaving_vault)
        .ok_or(LaunchFundError::Underflow)?;

    // Update contributor count if fully withdrawn
    if contributor.amount == 0 {
        launch_fund.contributor_count = launch_fund
            .contributor_count
            .checked_sub(1)
            .ok_or(LaunchFundError::Underflow)?;
    }

    launch_fund.last_activity = timestamp;

    // ========================================================================
    // UPDATE MAJORITY HOLDER
    // ========================================================================

    let majority_update = update_majority_holder_after_withdrawal(
        launch_fund,
        contributor,
        ctx.accounts.potential_new_majority.as_ref().map(|a| a.as_ref()),
    )?;

    // ========================================================================
    // NOTE: CONTRIBUTOR ACCOUNT CLEANUP
    // ========================================================================
    // See approve.rs for details. Zero-balance contributor accounts remain
    // but contributor_count is decremented. Safe and accounts can be cleaned
    // up via claim_refund or a future cleanup instruction.

    // ========================================================================
    // TRANSFER FUNDS (using CPI with vault PDA as signer)
    // ========================================================================

    // Prepare vault signer seeds
    let fund_key = ctx.accounts.launch_fund.key();
    let vault_bump = ctx.accounts.launch_fund.vault_bump;
    let vault_seeds = &[VAULT_SEED, fund_key.as_ref(), &[vault_bump]];
    let vault_signer = &[&vault_seeds[..]];

    // Transfer payout to recipient
    if payout > 0 {
        system_program::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.recipient.to_account_info(),
                },
                vault_signer,
            ),
            payout,
        )?;
    }

    // Transfer total platform fee (includes arbiter fee)
    if total_platform_fee > 0 {
        system_program::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.platform_fee_wallet.to_account_info(),
                },
                vault_signer,
            ),
            total_platform_fee,
        )?;
    }

    // ========================================================================
    // EMIT EVENTS
    // ========================================================================

    emit!(ArbiterWithdrawalApproved {
        fund: ctx.accounts.launch_fund.key(),
        contributor: ctx.accounts.withdrawal_request.contributor_wallet,
        amount,
        fee: total_fee,
        arbiter_fee,
        payout,
        arbiter: ctx.accounts.arbiter.key(),
        timestamp,
    });

    if majority_update.changed {
        emit!(MajorityHolderChanged {
            fund: ctx.accounts.launch_fund.key(),
            previous_holder: majority_update.previous_holder.unwrap_or_default(),
            new_holder: majority_update.current_holder,
            new_holder_amount: majority_update.current_amount,
            reason: "withdrawal".to_string(),
            timestamp,
        });
    }

    msg!(
        "Arbiter approved withdrawal: {} lamports to {}, total fee: {} (arbiter: {})",
        payout,
        ctx.accounts.withdrawal_request.contributor_wallet,
        total_fee,
        arbiter_fee
    );

    Ok(())
}

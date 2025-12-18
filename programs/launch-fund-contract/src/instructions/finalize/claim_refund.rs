// ============================================================================
// CLAIM REFUND INSTRUCTION
// ============================================================================
// Allows a contributor to claim their refund during the Refunding state.
//
// Key Features:
// - Transfers contribution amount to contributor
// - If arbiter-initiated refund, deducts 0.5% arbiter fee
// - Closes the contributor account (rent returned to contributor)
// - When all contributors have claimed, transitions to Refunded status
//
// Fee Structure:
// - Majority holder initiated refund: No fee
// - Arbiter initiated refund: 0.5% fee goes to platform
//
// Why Claim-Based:
// - More reliable than batch refunds (which could fail with many contributors)
// - Each contributor claims when ready
// - Gas cost distributed among claimants
//
// Security Considerations:
// - Fund must be in Refunding status
// - Only the contributor's wallet can claim their own refund
// - Contributor account is verified and closed
// ============================================================================

use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::{RefundClaimed, FundFullyRefunded};
use crate::state::{LaunchFund, Contributor, FundStatus};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct ClaimRefund<'info> {
    /// The contributor claiming their refund
    #[account(mut)]
    pub contributor_wallet: Signer<'info>,

    /// The Launch Fund
    #[account(
        mut,
        seeds = [LAUNCH_FUND_SEED, launch_fund.creator.as_ref(), launch_fund.project_name.as_bytes()],
        bump = launch_fund.bump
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

    /// The contributor's record (will be closed)
    #[account(
        mut,
        close = contributor_wallet,
        seeds = [CONTRIBUTOR_SEED, launch_fund.key().as_ref(), contributor_wallet.key().as_ref()],
        bump = contributor.bump,
        constraint = contributor.wallet == contributor_wallet.key() @ LaunchFundError::ContributorWalletMismatch,
        constraint = contributor.fund == launch_fund.key() @ LaunchFundError::ContributorFundMismatch
    )]
    pub contributor: Account<'info, Contributor>,

    /// Platform fee wallet - receives arbiter fee if arbiter-initiated refund
    /// CHECK: Must match the fund's platform_fee_wallet
    #[account(
        mut,
        constraint = platform_fee_wallet.key() == launch_fund.platform_fee_wallet @ LaunchFundError::InvalidVault
    )]
    pub platform_fee_wallet: UncheckedAccount<'info>,

    /// System program
    pub system_program: Program<'info, System>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<ClaimRefund>) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;

    // Check fund status is Refunding
    require!(
        launch_fund.status == FundStatus::Refunding,
        LaunchFundError::FundNotRefunding
    );

    // ========================================================================
    // CALCULATE REFUND AMOUNT AND FEES
    // ========================================================================

    let contributor_amount = ctx.accounts.contributor.amount;

    // Calculate arbiter fee if this was an arbiter-initiated refund
    let (arbiter_fee, refund_amount) = if launch_fund.arbiter_initiated_refund {
        // Arbiter fee = 0.5% of contribution
        let fee = (contributor_amount as u128)
            .checked_mul(ARBITER_FEE_BPS as u128)
            .ok_or(LaunchFundError::Overflow)?
            .checked_div(BPS_DENOMINATOR as u128)
            .ok_or(LaunchFundError::DivisionByZero)? as u64;

        let payout = contributor_amount
            .checked_sub(fee)
            .ok_or(LaunchFundError::Underflow)?;

        (fee, payout)
    } else {
        // No fee for majority holder initiated refunds
        (0u64, contributor_amount)
    };

    // ========================================================================
    // GET CURRENT TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // TRANSFER REFUND (using CPI with vault PDA as signer)
    // ========================================================================

    // Prepare vault signer seeds
    let fund_key = ctx.accounts.launch_fund.key();
    let vault_bump = ctx.accounts.launch_fund.vault_bump;
    let vault_seeds = &[VAULT_SEED, fund_key.as_ref(), &[vault_bump]];
    let vault_signer = &[&vault_seeds[..]];

    // Transfer refund to contributor
    if refund_amount > 0 {
        system_program::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.contributor_wallet.to_account_info(),
                },
                vault_signer,
            ),
            refund_amount,
        )?;
    }

    // Transfer arbiter fee to platform (if applicable)
    if arbiter_fee > 0 {
        system_program::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.platform_fee_wallet.to_account_info(),
                },
                vault_signer,
            ),
            arbiter_fee,
        )?;
    }

    // ========================================================================
    // UPDATE LAUNCH FUND STATE
    // ========================================================================

    let launch_fund = &mut ctx.accounts.launch_fund;

    // Subtract full contributor amount (both refund and arbiter fee come from total_funds)
    launch_fund.total_funds = launch_fund
        .total_funds
        .checked_sub(contributor_amount)
        .ok_or(LaunchFundError::Underflow)?;

    launch_fund.contributor_count = launch_fund
        .contributor_count
        .checked_sub(1)
        .ok_or(LaunchFundError::Underflow)?;

    launch_fund.last_activity = timestamp;

    let remaining_contributors = launch_fund.contributor_count;

    // ========================================================================
    // CHECK IF FULLY REFUNDED
    // ========================================================================

    if remaining_contributors == 0 {
        launch_fund.status = FundStatus::Refunded;

        emit!(FundFullyRefunded {
            fund: launch_fund.key(),
            total_refunded: contributor_amount, // Last claim amount
            timestamp,
        });
    }

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(RefundClaimed {
        fund: launch_fund.key(),
        contributor: ctx.accounts.contributor_wallet.key(),
        amount: refund_amount,
        remaining_contributors,
        timestamp,
    });

    if arbiter_fee > 0 {
        msg!(
            "Refund claimed: {} lamports to {} (arbiter fee: {}). Remaining contributors: {}",
            refund_amount,
            ctx.accounts.contributor_wallet.key(),
            arbiter_fee,
            remaining_contributors
        );
    } else {
        msg!(
            "Refund claimed: {} lamports to {}. Remaining contributors: {}",
            refund_amount,
            ctx.accounts.contributor_wallet.key(),
            remaining_contributors
        );
    }

    Ok(())
}

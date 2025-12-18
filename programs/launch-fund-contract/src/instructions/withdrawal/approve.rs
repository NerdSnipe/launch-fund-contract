// ============================================================================
// APPROVE WITHDRAWAL INSTRUCTION
// ============================================================================
// Allows the majority holder to approve a pending withdrawal request.
//
// Key Features:
// - Calculates and distributes fees (60% platform, 40% stays in fund)
// - Transfers net amount to contributor
// - Updates contributor balance and fund totals
// - Recalculates majority holder if needed
// - Closes withdrawal request account
//
// Fee Calculation:
// - fee = amount * withdrawal_fee_bps / 10000
// - platform_fee = fee * 60 / 100
// - fund_fee = fee - platform_fee (stays in vault for remaining contributors)
// - payout = amount - fee
//
// Security Considerations:
// - Only majority holder can approve
// - Fund must be in Open status
// - Request must be Pending
// - Uses checked arithmetic
// ============================================================================

use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::{WithdrawalApproved, MajorityHolderChanged};
use crate::state::{LaunchFund, Contributor, WithdrawalRequest};
use crate::utils::majority_holder::update_majority_holder_after_withdrawal;

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct ApproveWithdrawal<'info> {
    /// The majority holder approving the withdrawal
    #[account(mut)]
    pub approver: Signer<'info>,

    /// The Launch Fund
    #[account(
        mut,
        seeds = [LAUNCH_FUND_SEED, launch_fund.creator.as_ref(), launch_fund.project_name.as_bytes()],
        bump = launch_fund.bump,
        constraint = launch_fund.current_majority_holder == approver.key() @ LaunchFundError::NotMajorityHolder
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

    /// The contributor's record (to update balance)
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

    /// Optional: New majority holder candidate (if current majority is withdrawing)
    /// This account should be the contributor with the highest balance after this withdrawal
    pub potential_new_majority: Option<Account<'info, Contributor>>,

    /// System program for transfers
    pub system_program: Program<'info, System>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<ApproveWithdrawal>) -> Result<()> {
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

    let amount = ctx.accounts.withdrawal_request.amount;

    // Verify contributor has sufficient balance
    require!(
        ctx.accounts.contributor.amount >= amount,
        LaunchFundError::InsufficientContributorBalance
    );

    // ========================================================================
    // CALCULATE FEES
    // ========================================================================

    // fee = amount * withdrawal_fee_bps / 10000
    let fee = (amount as u128)
        .checked_mul(launch_fund.withdrawal_fee_bps as u128)
        .ok_or(LaunchFundError::Overflow)?
        .checked_div(BPS_DENOMINATOR as u128)
        .ok_or(LaunchFundError::DivisionByZero)? as u64;

    // platform_fee = fee * 60 / 100
    let platform_fee = (fee as u128)
        .checked_mul(PLATFORM_FEE_SHARE_PERCENT as u128)
        .ok_or(LaunchFundError::Overflow)?
        .checked_div(100)
        .ok_or(LaunchFundError::DivisionByZero)? as u64;

    // fund_fee = fee - platform_fee (stays in vault)
    let fund_fee = fee
        .checked_sub(platform_fee)
        .ok_or(LaunchFundError::Underflow)?;

    // payout = amount - fee
    let payout = amount
        .checked_sub(fee)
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

    // Decrease total_funds by payout + platform_fee (fund_fee stays)
    let funds_leaving_vault = payout
        .checked_add(platform_fee)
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
    // When a contributor's balance reaches 0, their contributor_count is
    // decremented but the account remains with zero balance. This is because
    // manually closing accounts during the same transaction as other Anchor
    // account closures (withdrawal_request) causes lamport accounting issues.
    //
    // Zero-balance contributor accounts can be cleaned up via:
    // 1. The claim_refund instruction (which properly closes accounts)
    // 2. A future cleanup instruction if needed
    //
    // This is safe because:
    // - contributor_count accurately reflects active contributors
    // - The account holds no funds (amount = 0)
    // - Rent is minimal and can be reclaimed later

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

    // Transfer platform fee
    if platform_fee > 0 {
        system_program::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.platform_fee_wallet.to_account_info(),
                },
                vault_signer,
            ),
            platform_fee,
        )?;
    }

    // ========================================================================
    // EMIT EVENTS
    // ========================================================================

    emit!(WithdrawalApproved {
        fund: ctx.accounts.launch_fund.key(),
        contributor: ctx.accounts.withdrawal_request.contributor_wallet,
        amount,
        fee,
        platform_fee,
        fund_fee_retained: fund_fee,
        payout,
        approved_by: ctx.accounts.approver.key(),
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
        "Withdrawal approved: {} lamports to {}, fee: {} (platform: {}, fund: {})",
        payout,
        ctx.accounts.withdrawal_request.contributor_wallet,
        fee,
        platform_fee,
        fund_fee
    );

    Ok(())
}

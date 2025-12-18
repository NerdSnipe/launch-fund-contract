// ============================================================================
// DEPOSIT INSTRUCTION
// ============================================================================
// Allows any wallet to deposit SOL into an existing Launch Fund.
//
// Key Features:
// - Creates contributor record if first deposit
// - Updates existing contributor record if subsequent deposit
// - Updates majority holder if this contributor now has the most
// - Deposits allowed even when fund is Paused (arbiter investigation)
//
// Security Considerations:
// - Validates fund is in Open or Paused status
// - Validates deposit amount is greater than zero
// - Uses checked arithmetic for all calculations
// ============================================================================

use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::{DepositMade, MajorityHolderChanged};
use crate::state::{LaunchFund, Contributor};
use crate::utils::{validation::validate_deposit_amount, majority_holder::update_majority_holder_after_deposit};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct Deposit<'info> {
    /// The wallet making the deposit
    #[account(mut)]
    pub depositor: Signer<'info>,

    /// The Launch Fund to deposit into
    #[account(
        mut,
        seeds = [LAUNCH_FUND_SEED, launch_fund.creator.as_ref(), launch_fund.project_name.as_bytes()],
        bump = launch_fund.bump
    )]
    pub launch_fund: Account<'info, LaunchFund>,

    /// The vault receiving the deposit
    /// CHECK: Vault PDA verified by seeds
    #[account(
        mut,
        seeds = [VAULT_SEED, launch_fund.key().as_ref()],
        bump = launch_fund.vault_bump
    )]
    pub vault: SystemAccount<'info>,

    /// The depositor's contributor record
    /// Will be created if this is their first deposit
    #[account(
        init_if_needed,
        payer = depositor,
        space = Contributor::SPACE,
        seeds = [CONTRIBUTOR_SEED, launch_fund.key().as_ref(), depositor.key().as_ref()],
        bump
    )]
    pub contributor: Account<'info, Contributor>,

    /// Platform fee wallet - receives protocol fees for new contributors
    /// CHECK: Must match the fund's platform_fee_wallet
    #[account(
        mut,
        constraint = platform_fee_wallet.key() == launch_fund.platform_fee_wallet @ LaunchFundError::InvalidVault
    )]
    pub platform_fee_wallet: UncheckedAccount<'info>,

    /// System program for account creation and transfers
    pub system_program: Program<'info, System>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;

    // Check fund status allows deposits (Open or Paused)
    require!(
        launch_fund.status.allows_deposits(),
        LaunchFundError::FundTerminal
    );

    // Validate deposit amount
    validate_deposit_amount(amount)?;

    // ========================================================================
    // GET CURRENT TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // UPDATE CONTRIBUTOR RECORD
    // ========================================================================

    let contributor = &mut ctx.accounts.contributor;
    let is_new_contributor = contributor.amount == 0 && contributor.joined_at == 0;

    if is_new_contributor {
        // First deposit - initialize contributor record
        contributor.bump = ctx.bumps.contributor;
        contributor.fund = ctx.accounts.launch_fund.key();
        contributor.wallet = ctx.accounts.depositor.key();
        contributor.joined_at = timestamp;
        contributor.is_creator = false; // Creator is set during fund initialization
    }

    // Update contribution amount
    contributor.amount = contributor
        .amount
        .checked_add(amount)
        .ok_or(LaunchFundError::Overflow)?;
    contributor.last_deposit_at = timestamp;

    let new_total_contribution = contributor.amount;

    // ========================================================================
    // UPDATE LAUNCH FUND STATE
    // ========================================================================

    let launch_fund = &mut ctx.accounts.launch_fund;

    // Update total funds
    launch_fund.total_funds = launch_fund
        .total_funds
        .checked_add(amount)
        .ok_or(LaunchFundError::Overflow)?;

    // Update contributor count if new
    if is_new_contributor {
        launch_fund.contributor_count = launch_fund
            .contributor_count
            .checked_add(1)
            .ok_or(LaunchFundError::Overflow)?;
    }

    // Update last activity
    launch_fund.last_activity = timestamp;

    // ========================================================================
    // UPDATE MAJORITY HOLDER
    // ========================================================================

    // Check if this deposit changes the majority holder
    let majority_update = update_majority_holder_after_deposit(
        launch_fund,
        &ctx.accounts.contributor,
    );

    // ========================================================================
    // TRANSFER DEPOSIT TO VAULT
    // ========================================================================

    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.depositor.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            },
        ),
        amount,
    )?;

    // ========================================================================
    // TRANSFER PROTOCOL FEE FOR NEW CONTRIBUTORS
    // ========================================================================

    let protocol_fee = if is_new_contributor && CONTRIBUTOR_CREATION_FEE > 0 {
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.depositor.to_account_info(),
                    to: ctx.accounts.platform_fee_wallet.to_account_info(),
                },
            ),
            CONTRIBUTOR_CREATION_FEE,
        )?;
        CONTRIBUTOR_CREATION_FEE
    } else {
        0
    };

    // ========================================================================
    // EMIT EVENTS
    // ========================================================================

    emit!(DepositMade {
        fund: launch_fund.key(),
        depositor: ctx.accounts.depositor.key(),
        amount,
        new_total_contribution,
        fund_total: launch_fund.total_funds,
        is_new_contributor,
        protocol_fee,
        timestamp,
    });

    if majority_update.changed {
        emit!(MajorityHolderChanged {
            fund: launch_fund.key(),
            previous_holder: majority_update.previous_holder.unwrap_or_default(),
            new_holder: majority_update.current_holder,
            new_holder_amount: majority_update.current_amount,
            reason: "deposit".to_string(),
            timestamp,
        });
    }

    msg!(
        "Deposit of {} lamports from {}. New fund total: {}",
        amount,
        ctx.accounts.depositor.key(),
        launch_fund.total_funds
    );

    Ok(())
}

// ============================================================================
// INITIALIZE FUND INSTRUCTION
// ============================================================================
// Creates a new Launch Fund with an initial deposit from the creator.
//
// Security Considerations:
// - Validates all input string lengths
// - Validates withdrawal fee is within bounds
// - Requires non-zero initial deposit
// - Sets creator as initial majority holder
// - Arbiter and platform fee wallet are immutable after creation
// ============================================================================

use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::constants::*;
use crate::events::FundCreated;
use crate::state::{LaunchFund, Contributor, FundStatus};
use crate::utils::validation::*;

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
#[instruction(
    project_name: String,
    description: String,
    platform_url: String,
    withdrawal_fee_bps: u16,
    initial_deposit: u64
)]
pub struct InitializeFund<'info> {
    /// The wallet creating the fund - becomes the creator with tie-breaker privileges
    #[account(mut)]
    pub creator: Signer<'info>,

    /// The new Launch Fund account (PDA)
    /// Seeds: [b"launch_fund", creator, project_name]
    #[account(
        init,
        payer = creator,
        space = LaunchFund::SPACE,
        seeds = [LAUNCH_FUND_SEED, creator.key().as_ref(), project_name.as_bytes()],
        bump
    )]
    pub launch_fund: Account<'info, LaunchFund>,

    /// The vault PDA that holds all SOL contributions
    /// Seeds: [b"vault", launch_fund]
    /// CHECK: This is a PDA that will hold lamports, not a data account
    #[account(
        mut,
        seeds = [VAULT_SEED, launch_fund.key().as_ref()],
        bump
    )]
    pub vault: SystemAccount<'info>,

    /// Creator's contributor record
    /// Seeds: [b"contributor", launch_fund, creator]
    #[account(
        init,
        payer = creator,
        space = Contributor::SPACE,
        seeds = [CONTRIBUTOR_SEED, launch_fund.key().as_ref(), creator.key().as_ref()],
        bump
    )]
    pub creator_contributor: Account<'info, Contributor>,

    /// The platform's arbiter address
    /// This is verified to be a valid pubkey but not required to sign
    /// CHECK: Arbiter is any valid pubkey set by creator - verified by platform off-chain
    pub arbiter: UncheckedAccount<'info>,

    /// Platform fee wallet - receives protocol fees and 60% of withdrawal fees
    /// CHECK: Platform fee wallet is any valid pubkey set by creator
    #[account(mut)]
    pub platform_fee_wallet: UncheckedAccount<'info>,

    /// System program for account creation and transfers
    pub system_program: Program<'info, System>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(
    ctx: Context<InitializeFund>,
    project_name: String,
    description: String,
    platform_url: String,
    withdrawal_fee_bps: u16,
    initial_deposit: u64,
) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    // Validate string inputs
    validate_project_name(&project_name)?;
    validate_description(&description)?;
    validate_platform_url(&platform_url)?;

    // Validate fee
    validate_withdrawal_fee(withdrawal_fee_bps)?;

    // Validate initial deposit
    validate_initial_deposit(initial_deposit)?;

    // ========================================================================
    // GET CURRENT TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // INITIALIZE LAUNCH FUND
    // ========================================================================

    let launch_fund = &mut ctx.accounts.launch_fund;

    // Store bumps
    launch_fund.bump = ctx.bumps.launch_fund;
    launch_fund.vault_bump = ctx.bumps.vault;

    // Store metadata
    launch_fund.project_name = project_name.clone();
    launch_fund.description = description;
    launch_fund.platform_url = platform_url;

    // Store key addresses
    launch_fund.creator = ctx.accounts.creator.key();
    launch_fund.arbiter = ctx.accounts.arbiter.key();
    launch_fund.platform_fee_wallet = ctx.accounts.platform_fee_wallet.key();

    // Initialize launch params as None
    launch_fund.proposed_launch_params = None;
    launch_fund.launch_params_proposer = None;
    launch_fund.approved_launch_params = None;

    // Initialize fund state
    launch_fund.status = FundStatus::Open;
    launch_fund.total_funds = initial_deposit;
    launch_fund.withdrawal_fee_bps = withdrawal_fee_bps;
    launch_fund.contributor_count = 1;

    // Creator is the initial majority holder
    launch_fund.current_majority_holder = ctx.accounts.creator.key();
    launch_fund.majority_holder_amount = initial_deposit;

    // Timestamps
    launch_fund.created_at = timestamp;
    launch_fund.last_activity = timestamp;

    // Refund tracking
    launch_fund.arbiter_initiated_refund = false;

    // ========================================================================
    // INITIALIZE CREATOR'S CONTRIBUTOR RECORD
    // ========================================================================

    let contributor = &mut ctx.accounts.creator_contributor;

    contributor.bump = ctx.bumps.creator_contributor;
    contributor.fund = launch_fund.key();
    contributor.wallet = ctx.accounts.creator.key();
    contributor.amount = initial_deposit;
    contributor.joined_at = timestamp;
    contributor.last_deposit_at = timestamp;
    contributor.is_creator = true;

    // ========================================================================
    // TRANSFER INITIAL DEPOSIT TO VAULT
    // ========================================================================

    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.creator.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            },
        ),
        initial_deposit,
    )?;

    // ========================================================================
    // TRANSFER PROTOCOL FEE TO PLATFORM
    // ========================================================================

    if FUND_CREATION_FEE > 0 {
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.creator.to_account_info(),
                    to: ctx.accounts.platform_fee_wallet.to_account_info(),
                },
            ),
            FUND_CREATION_FEE,
        )?;
    }

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(FundCreated {
        fund: launch_fund.key(),
        creator: ctx.accounts.creator.key(),
        project_name,
        initial_deposit,
        withdrawal_fee_bps,
        arbiter: ctx.accounts.arbiter.key(),
        platform_fee_wallet: ctx.accounts.platform_fee_wallet.key(),
        protocol_fee: FUND_CREATION_FEE,
        timestamp,
    });

    msg!(
        "Launch Fund created: {} with initial deposit of {} lamports",
        launch_fund.key(),
        initial_deposit
    );

    Ok(())
}

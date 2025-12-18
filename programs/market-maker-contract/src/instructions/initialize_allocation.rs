// ============================================================================
// INITIALIZE ALLOCATION INSTRUCTION
// ============================================================================
// Creates a ContributorAllocation account for a contributor.
// Called after token is registered, before market becomes active.
//
// This instruction verifies the contributor data against the on-chain
// ContributorRecord created by the authority. This ensures only valid
// contributors with correct amounts can have allocations initialized.
//
// Flow:
// 1. receive_launch creates MarketMaker (status = Pending)
// 2. Authority creates ContributorRecords for each contributor
// 3. register_token registers the pump.fun token (status = TokenRegistered)
// 4. This instruction is called for each contributor (verifies against record)
// 5. Once all allocations initialized, status transitions to Active
//
// Security:
// - Verifies against ContributorRecord (created by authority)
// - Each contributor can only have one allocation
// - ContributorRecord is marked as used to prevent double-initialization
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::MarketMakerError;
use crate::events::AllocationCreated;
use crate::state::{
    MarketMaker, MarketMakerStatus,
    ContributorRecord,
    ContributorAllocation, AllocationStatus,
};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct InitializeAllocation<'info> {
    /// The payer for account creation (can be anyone - permissionless)
    #[account(mut)]
    pub payer: Signer<'info>,

    /// The Market Maker state account
    #[account(
        mut,
        seeds = [MARKET_MAKER_SEED, market_maker.launch_fund.as_ref()],
        bump = market_maker.bump,
        constraint = market_maker.status == MarketMakerStatus::TokenRegistered @ MarketMakerError::InvalidStatus
    )]
    pub market_maker: Account<'info, MarketMaker>,

    /// The contributor record (source of truth for contributor data)
    #[account(
        mut,
        seeds = [CONTRIBUTOR_RECORD_SEED, market_maker.key().as_ref(), contributor_record.wallet.as_ref()],
        bump = contributor_record.bump,
        constraint = contributor_record.market_maker == market_maker.key() @ MarketMakerError::ContributorRecordMismatch,
        constraint = !contributor_record.allocation_initialized @ MarketMakerError::AllocationAlreadyInitialized
    )]
    pub contributor_record: Account<'info, ContributorRecord>,

    /// The contributor allocation account (to be initialized)
    #[account(
        init,
        payer = payer,
        space = ContributorAllocation::SPACE,
        seeds = [ALLOCATION_SEED, market_maker.key().as_ref(), contributor_record.wallet.as_ref()],
        bump
    )]
    pub allocation: Account<'info, ContributorAllocation>,

    /// System program
    pub system_program: Program<'info, System>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<InitializeAllocation>) -> Result<()> {
    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    let market_maker = &mut ctx.accounts.market_maker;
    let contributor_record = &mut ctx.accounts.contributor_record;

    // ========================================================================
    // READ DATA FROM CONTRIBUTOR RECORD (source of truth)
    // ========================================================================

    let wallet = contributor_record.wallet;
    let sol_amount = contributor_record.sol_amount;
    let percentage_bps = contributor_record.percentage_bps;

    // ========================================================================
    // CALCULATE TOKEN ALLOCATION
    // ========================================================================
    // tokens_allocated = (percentage_bps / 10000) * total_tokens_for_distribution

    let tokens_allocated = (market_maker.total_tokens_for_distribution as u128)
        .checked_mul(percentage_bps as u128)
        .and_then(|n| n.checked_div(BPS_DENOMINATOR as u128))
        .ok_or(MarketMakerError::ArithmeticOverflow)? as u64;

    // ========================================================================
    // INITIALIZE ALLOCATION
    // ========================================================================

    let allocation = &mut ctx.accounts.allocation;

    allocation.bump = ctx.bumps.allocation;
    allocation.market_maker = market_maker.key();
    allocation.wallet = wallet;
    allocation.original_sol_amount = sol_amount;
    allocation.percentage_bps = percentage_bps;
    allocation.total_tokens_allocated = tokens_allocated;
    allocation.tokens_claimed = 0;
    allocation.last_claimed_milestone_index = 0;
    allocation.status = AllocationStatus::Active;
    allocation.created_at = timestamp;
    allocation.last_claim_at = 0;

    // ========================================================================
    // MARK CONTRIBUTOR RECORD AS USED
    // ========================================================================

    contributor_record.allocation_initialized = true;

    // ========================================================================
    // UPDATE MARKET MAKER
    // ========================================================================

    market_maker.allocations_initialized += 1;
    market_maker.last_activity = timestamp;

    // Check if all allocations are now initialized
    if market_maker.all_allocations_initialized() {
        market_maker.status = MarketMakerStatus::Active;
        msg!("All allocations initialized - Market Maker is now Active!");
    }

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(AllocationCreated {
        market_maker: market_maker.key(),
        allocation: allocation.key(),
        wallet,
        sol_amount,
        percentage_bps,
        timestamp,
    });

    msg!(
        "Allocation initialized for {}: {} tokens ({}bps)",
        wallet,
        tokens_allocated,
        percentage_bps
    );

    Ok(())
}

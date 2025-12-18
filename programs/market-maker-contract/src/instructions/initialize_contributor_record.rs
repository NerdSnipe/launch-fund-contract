// ============================================================================
// INITIALIZE CONTRIBUTOR RECORD INSTRUCTION
// ============================================================================
// Creates a ContributorRecord account to store contributor data on-chain.
// Called after receive_launch, before initialize_allocation.
//
// This instruction can only be called by the authority to ensure the
// contributor data is accurate. The data is verified during
// initialize_allocation.
//
// Flow:
// 1. receive_launch creates MarketMaker (status = Pending)
// 2. Authority calls this instruction for each contributor
// 3. register_token registers the pump.fun token
// 4. initialize_allocation verifies against ContributorRecord
//
// Security:
// - Only authority can create contributor records
// - Prevents arbitrary allocation initialization
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::MarketMakerError;
use crate::events::ContributorRecordCreated;
use crate::state::{MarketMaker, MarketMakerStatus, ContributorRecord};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
#[instruction(wallet: Pubkey)]
pub struct InitializeContributorRecord<'info> {
    /// The authority (must match market_maker.authority)
    #[account(mut)]
    pub authority: Signer<'info>,

    /// The Market Maker state account
    #[account(
        mut,
        seeds = [MARKET_MAKER_SEED, market_maker.launch_fund.as_ref()],
        bump = market_maker.bump,
        constraint = market_maker.is_authority(&authority.key()) @ MarketMakerError::NotAuthority,
        constraint = market_maker.status == MarketMakerStatus::Pending
            || market_maker.status == MarketMakerStatus::TokenRegistered @ MarketMakerError::InvalidStatus
    )]
    pub market_maker: Account<'info, MarketMaker>,

    /// The contributor record account (to be initialized)
    #[account(
        init,
        payer = authority,
        space = ContributorRecord::SPACE,
        seeds = [CONTRIBUTOR_RECORD_SEED, market_maker.key().as_ref(), wallet.as_ref()],
        bump
    )]
    pub contributor_record: Account<'info, ContributorRecord>,

    /// System program
    pub system_program: Program<'info, System>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(
    ctx: Context<InitializeContributorRecord>,
    wallet: Pubkey,
    sol_amount: u64,
    percentage_bps: u16,
) -> Result<()> {
    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // INITIALIZE CONTRIBUTOR RECORD
    // ========================================================================

    let contributor_record = &mut ctx.accounts.contributor_record;

    contributor_record.bump = ctx.bumps.contributor_record;
    contributor_record.market_maker = ctx.accounts.market_maker.key();
    contributor_record.wallet = wallet;
    contributor_record.sol_amount = sol_amount;
    contributor_record.percentage_bps = percentage_bps;
    contributor_record.allocation_initialized = false;
    contributor_record.created_at = timestamp;

    // ========================================================================
    // UPDATE MARKET MAKER (track records created)
    // ========================================================================

    let market_maker = &mut ctx.accounts.market_maker;
    market_maker.last_activity = timestamp;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(ContributorRecordCreated {
        market_maker: market_maker.key(),
        contributor_record: contributor_record.key(),
        wallet,
        sol_amount,
        percentage_bps,
        timestamp,
    });

    msg!(
        "Contributor record created for {}: {} lamports ({}bps)",
        wallet,
        sol_amount,
        percentage_bps
    );

    Ok(())
}

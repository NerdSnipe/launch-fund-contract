// ============================================================================
// CLAIM TOKENS INSTRUCTION
// ============================================================================
// Allows contributors to claim their unlocked tokens based on the
// marketcap-based unlock schedule.
//
// Unlock Logic:
// - If marketcap_reached: unlocked = days_since * unlock_percentage_per_day_bps
// - Else if deadline passed: unlocked = 100% (fallback)
// - Else: unlocked = 0% (nothing claimable yet)
//
// Contributors can claim multiple times as more tokens unlock.
//
// Flow:
// 1. Check if marketcap reached OR deadline passed
// 2. Calculate total unlocked percentage based on days since MC confirmation
// 3. Calculate claimable tokens (unlocked - already claimed)
// 4. Transfer tokens from distribution vault to contributor
// 5. Update allocation state
//
// Security:
// - Only the contributor (wallet owner) can claim their tokens
// - Cannot claim more than allocated
// - Cannot claim while market is paused
// - Cannot claim if neither marketcap nor deadline reached
// ============================================================================

use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount, transfer, Transfer};
use anchor_spl::associated_token::AssociatedToken;
use crate::constants::*;
use crate::errors::MarketMakerError;
use crate::events::TokensClaimed;
use crate::state::{
    MarketMaker, MarketMakerStatus,
    ContributorAllocation, AllocationStatus,
};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct ClaimTokens<'info> {
    /// The contributor claiming tokens (must match allocation.wallet)
    #[account(mut)]
    pub contributor: Signer<'info>,

    /// The Market Maker state account
    #[account(
        mut,
        seeds = [MARKET_MAKER_SEED, market_maker.launch_fund.as_ref()],
        bump = market_maker.bump,
        constraint = market_maker.is_active() @ MarketMakerError::InvalidStatus,
        constraint = !market_maker.is_paused() @ MarketMakerError::MarketPaused
    )]
    pub market_maker: Account<'info, MarketMaker>,

    /// The contributor's allocation
    #[account(
        mut,
        seeds = [ALLOCATION_SEED, market_maker.key().as_ref(), contributor.key().as_ref()],
        bump = allocation.bump,
        constraint = allocation.wallet == contributor.key() @ MarketMakerError::NotAllocationOwner,
        constraint = allocation.status == AllocationStatus::Active @ MarketMakerError::AllocationFullyClaimed
    )]
    pub allocation: Account<'info, ContributorAllocation>,

    /// Distribution vault holding tokens for distribution
    #[account(
        mut,
        seeds = [DISTRIBUTION_VAULT_SEED, market_maker.key().as_ref()],
        bump,
        constraint = distribution_vault.mint == market_maker.token_mint.unwrap()
    )]
    pub distribution_vault: Account<'info, TokenAccount>,

    /// Contributor's token account (destination)
    #[account(
        init_if_needed,
        payer = contributor,
        associated_token::mint = token_mint,
        associated_token::authority = contributor
    )]
    pub contributor_token_account: Account<'info, TokenAccount>,

    /// The token mint
    /// CHECK: Verified against market_maker.token_mint
    #[account(
        constraint = token_mint.key() == market_maker.token_mint.unwrap() @ MarketMakerError::TokenNotRegistered
    )]
    pub token_mint: AccountInfo<'info>,

    /// Token program
    pub token_program: Program<'info, Token>,

    /// Associated token program
    pub associated_token_program: Program<'info, AssociatedToken>,

    /// System program
    pub system_program: Program<'info, System>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<ClaimTokens>) -> Result<()> {
    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    let market_maker = &ctx.accounts.market_maker;
    let allocation = &mut ctx.accounts.allocation;

    // ========================================================================
    // CALCULATE CLAIMABLE AMOUNT
    // ========================================================================

    let unlocked_percentage_bps = market_maker.calculate_unlocked_percentage_bps(timestamp);
    let claimable = allocation.calculate_claimable_tokens(unlocked_percentage_bps);

    require!(
        claimable > 0,
        MarketMakerError::NoTokensToClaim
    );

    // ========================================================================
    // TRANSFER TOKENS
    // ========================================================================

    // Build signer seeds for the market_maker PDA
    let launch_fund_key = market_maker.launch_fund;
    let bump = market_maker.bump;
    let signer_seeds: &[&[&[u8]]] = &[&[
        MARKET_MAKER_SEED,
        launch_fund_key.as_ref(),
        &[bump],
    ]];

    let transfer_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.distribution_vault.to_account_info(),
            to: ctx.accounts.contributor_token_account.to_account_info(),
            authority: ctx.accounts.market_maker.to_account_info(),
        },
        signer_seeds,
    );

    transfer(transfer_ctx, claimable)?;

    // ========================================================================
    // UPDATE ALLOCATION STATE
    // ========================================================================

    allocation.tokens_claimed = allocation.tokens_claimed
        .checked_add(claimable)
        .ok_or(MarketMakerError::ArithmeticOverflow)?;
    allocation.last_claim_at = timestamp;

    // Check if fully claimed
    let remaining = allocation.total_tokens_allocated
        .saturating_sub(allocation.tokens_claimed);

    if remaining == 0 {
        allocation.status = AllocationStatus::FullyClaimed;

        // Update market maker count
        let market_maker = &mut ctx.accounts.market_maker;
        market_maker.fully_claimed_count += 1;

        // Check if all allocations are fully claimed
        if market_maker.fully_claimed_count >= market_maker.contributor_count {
            market_maker.status = MarketMakerStatus::Completed;
            msg!("All allocations fully claimed - Market Maker is now Completed!");
        }
    }

    // Update last activity
    let market_maker = &mut ctx.accounts.market_maker;
    market_maker.last_activity = timestamp;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(TokensClaimed {
        market_maker: market_maker.key(),
        allocation: ctx.accounts.allocation.key(),
        wallet: ctx.accounts.contributor.key(),
        amount_claimed: claimable,
        total_claimed: ctx.accounts.allocation.tokens_claimed,
        remaining,
        timestamp,
    });

    msg!(
        "Claimed {} tokens. Total claimed: {}, Remaining: {}",
        claimable,
        ctx.accounts.allocation.tokens_claimed,
        remaining
    );

    Ok(())
}

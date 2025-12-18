// ============================================================================
// CONFIRM MARKETCAP REACHED INSTRUCTION
// ============================================================================
// Called by authority or arbiter to confirm that the target marketcap has been
// reached on the external market (pump.fun).
//
// This instruction:
// - Verifies the caller is authorized (authority OR arbiter)
// - Sets marketcap_reached = true
// - Records the timestamp when marketcap was confirmed
// - Triggers the unlock countdown (x% per day from this point)
//
// Security:
// - Only authority or arbiter can call this
// - Can only be called once (marketcap_reached must be false)
// - Market maker must be in Active status
// - Marketcap verification is off-chain (authority/arbiter trusted)
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::MarketMakerError;
use crate::events::MarketcapConfirmed;
use crate::state::{MarketMaker, MarketMakerStatus};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct ConfirmMarketcapReached<'info> {
    /// The signer (must be authority OR arbiter)
    pub signer: Signer<'info>,

    /// The Market Maker state account
    #[account(
        mut,
        seeds = [MARKET_MAKER_SEED, market_maker.launch_fund.as_ref()],
        bump = market_maker.bump,
        constraint = market_maker.status == MarketMakerStatus::Active @ MarketMakerError::InvalidStatus,
        constraint = !market_maker.marketcap_reached @ MarketMakerError::MarketcapAlreadyConfirmed,
        constraint = market_maker.can_confirm_marketcap(&signer.key()) @ MarketMakerError::NotAuthorizedToConfirm
    )]
    pub market_maker: Account<'info, MarketMaker>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<ConfirmMarketcapReached>) -> Result<()> {
    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    let market_maker = &mut ctx.accounts.market_maker;
    let signer = ctx.accounts.signer.key();

    // ========================================================================
    // SET MARKETCAP REACHED
    // ========================================================================

    market_maker.marketcap_reached = true;
    market_maker.marketcap_reached_at = timestamp;
    market_maker.last_activity = timestamp;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(MarketcapConfirmed {
        market_maker: market_maker.key(),
        target_marketcap_usd: market_maker.target_marketcap_usd,
        confirmed_by: signer,
        timestamp,
    });

    // ========================================================================
    // LOG INFO
    // ========================================================================

    let role = if market_maker.is_authority(&signer) {
        "authority"
    } else {
        "arbiter"
    };

    msg!("=== MARKETCAP CONFIRMED ===");
    msg!("Confirmed by: {} ({})", signer, role);
    msg!("Target marketcap: ${}", market_maker.target_marketcap_usd);
    msg!("Unlock rate: {}bps per day", market_maker.unlock_percentage_per_day_bps);
    msg!("Confirmation timestamp: {}", timestamp);
    msg!("");
    msg!("Token unlock countdown has started!");
    msg!("Contributors can now begin claiming tokens as they unlock.");

    Ok(())
}

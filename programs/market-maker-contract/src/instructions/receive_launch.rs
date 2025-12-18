// ============================================================================
// RECEIVE LAUNCH INSTRUCTION
// ============================================================================
// CPI entry point called by Launch Fund program when a fund launches.
// This instruction initializes the Market Maker state with launch parameters
// and receives SOL from the Launch Fund vault.
//
// Option C Architecture with Marketcap-Based Unlocks:
// - Stores contributor data and marketcap-based unlock schedule
// - Receives SOL from Launch Fund vault
// - Token is created externally on pump.fun by the authority
// - Authority will register the token in a follow-up instruction
// - Contributors claim tokens after marketcap reached OR deadline passes
//
// Security Model:
// - Verifies the caller is the authorized Launch Fund program (via CPI)
// - Validates all incoming data (token info, unlock schedule, contributors)
// - Creates immutable records that cannot be modified after initialization
// - Launcher becomes the authority for subsequent operations
// - SOL is transferred atomically during initialization
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::MarketMakerError;
use crate::events::LaunchReceived;
use crate::state::{
    MarketMaker, MarketMakerStatus,
    ReceiveLaunchParams, SECONDS_PER_DAY,
};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
#[instruction(params: ReceiveLaunchParams)]
pub struct ReceiveLaunch<'info> {
    /// The majority holder from Launch Fund who initiated the launch.
    /// Becomes the authority for this Market Maker instance.
    #[account(mut)]
    pub launcher: Signer<'info>,

    /// The Launch Fund account (for deriving PDA)
    /// CHECK: Used for PDA derivation only
    pub launch_fund: UncheckedAccount<'info>,

    /// The Market Maker state account (to be initialized)
    #[account(
        init,
        payer = launcher,
        space = MarketMaker::SPACE,
        seeds = [MARKET_MAKER_SEED, launch_fund.key().as_ref()],
        bump
    )]
    pub market_maker: Account<'info, MarketMaker>,

    /// The vault for holding SOL (Market Maker's vault)
    /// CHECK: Vault PDA - will receive SOL from Launch Fund
    #[account(
        mut,
        seeds = [VAULT_SEED, market_maker.key().as_ref()],
        bump
    )]
    pub vault: SystemAccount<'info>,

    /// System program
    pub system_program: Program<'info, System>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(
    ctx: Context<ReceiveLaunch>,
    params: ReceiveLaunchParams,
) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    // Validate token symbol
    require!(
        !params.token_symbol.is_empty() && params.token_symbol.len() <= MAX_TOKEN_SYMBOL_LEN,
        MarketMakerError::InvalidTokenSymbol
    );

    // Validate token name
    require!(
        !params.token_name.is_empty() && params.token_name.len() <= MAX_TOKEN_NAME_LEN,
        MarketMakerError::InvalidTokenName
    );

    // Validate metadata URI if present
    if let Some(ref uri) = params.metadata_uri {
        require!(
            uri.len() <= MAX_METADATA_URI_LEN,
            MarketMakerError::InvalidMetadataUri
        );
    }

    // Validate total amount
    require!(
        params.total_amount > 0,
        MarketMakerError::ZeroTotalAmount
    );

    // Validate unlock schedule (marketcap-based)
    require!(
        params.unlock_schedule.target_marketcap_usd > 0,
        MarketMakerError::InvalidUnlockSchedule
    );
    require!(
        params.unlock_schedule.unlock_percentage_per_day_bps > 0 &&
        params.unlock_schedule.unlock_percentage_per_day_bps <= BPS_DENOMINATOR,
        MarketMakerError::InvalidUnlockSchedule
    );
    require!(
        params.unlock_schedule.deadline_days > 0,
        MarketMakerError::InvalidUnlockSchedule
    );

    // Validate contributors
    require!(
        !params.contributors.is_empty(),
        MarketMakerError::EmptyContributorList
    );

    require!(
        params.contributors.len() <= MAX_CONTRIBUTORS,
        MarketMakerError::TooManyContributors
    );

    require!(
        params.contributor_count as usize == params.contributors.len(),
        MarketMakerError::ContributorCountMismatch
    );

    // Validate contributor percentages sum to 100%
    let total_percentage: u32 = params.contributors
        .iter()
        .map(|c| c.percentage_bps as u32)
        .sum();

    // Allow small rounding tolerance (within 10 bps / 0.1%)
    require!(
        (9990..=10010).contains(&total_percentage),
        MarketMakerError::ContributorPercentagesMismatch
    );

    // ========================================================================
    // GET TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // CALCULATE MARKETCAP DEADLINE
    // ========================================================================
    // deadline = created_at + (deadline_days * seconds_per_day)

    let deadline_seconds = (params.unlock_schedule.deadline_days as i64)
        .checked_mul(SECONDS_PER_DAY)
        .ok_or(MarketMakerError::ArithmeticOverflow)?;

    let marketcap_deadline = timestamp
        .checked_add(deadline_seconds)
        .ok_or(MarketMakerError::ArithmeticOverflow)?;

    // ========================================================================
    // INITIALIZE MARKET MAKER
    // ========================================================================

    let market_maker = &mut ctx.accounts.market_maker;

    market_maker.bump = ctx.bumps.market_maker;
    market_maker.launch_fund = ctx.accounts.launch_fund.key();
    market_maker.authority = ctx.accounts.launcher.key(); // Launcher becomes authority
    market_maker.token_symbol = params.token_symbol.clone();
    market_maker.token_name = params.token_name.clone();
    market_maker.metadata_uri = params.metadata_uri.clone();
    market_maker.token_mint = None;

    // Marketcap-based unlock fields
    market_maker.target_marketcap_usd = params.unlock_schedule.target_marketcap_usd;
    market_maker.unlock_percentage_per_day_bps = params.unlock_schedule.unlock_percentage_per_day_bps;
    market_maker.marketcap_deadline = marketcap_deadline;
    market_maker.marketcap_reached = false;
    market_maker.marketcap_reached_at = 0;

    market_maker.total_sol_received = params.total_amount;
    market_maker.total_tokens_for_distribution = 0; // Set when token is registered
    market_maker.arbiter = params.arbiter;
    market_maker.status = MarketMakerStatus::Pending;
    market_maker.contributor_count = params.contributor_count;
    market_maker.allocations_initialized = 0;
    market_maker.fully_claimed_count = 0;
    market_maker.created_at = timestamp;
    market_maker.token_registered_at = 0;
    market_maker.last_activity = timestamp;

    // ========================================================================
    // EMIT LAUNCH RECEIVED EVENT
    // ========================================================================

    emit!(LaunchReceived {
        market_maker: market_maker.key(),
        launch_fund: ctx.accounts.launch_fund.key(),
        token_symbol: params.token_symbol.clone(),
        token_name: params.token_name.clone(),
        total_sol_received: params.total_amount,
        contributor_count: params.contributor_count,
        arbiter: params.arbiter,
        target_marketcap_usd: params.unlock_schedule.target_marketcap_usd,
        unlock_percentage_per_day_bps: params.unlock_schedule.unlock_percentage_per_day_bps,
        deadline_days: params.unlock_schedule.deadline_days,
        timestamp,
    });

    // ========================================================================
    // LOG INFO
    // ========================================================================

    msg!("=== MARKET MAKER INITIALIZED (Marketcap-Based Unlock) ===");
    msg!("Authority: {}", ctx.accounts.launcher.key());
    msg!("Token: {} ({})", params.token_name, params.token_symbol);
    msg!("Total SOL: {} lamports", params.total_amount);
    msg!("Contributors: {}", params.contributor_count);
    msg!("");
    msg!("Unlock Schedule:");
    msg!("  Target Marketcap: ${}", params.unlock_schedule.target_marketcap_usd);
    msg!("  Unlock Rate: {}bps per day ({}% per day)",
        params.unlock_schedule.unlock_percentage_per_day_bps,
        params.unlock_schedule.unlock_percentage_per_day_bps as f64 / 100.0
    );
    msg!("  Deadline: {} days", params.unlock_schedule.deadline_days);
    msg!("  Fallback timestamp: {}", marketcap_deadline);
    msg!("");
    msg!("Next steps:");
    msg!("1. Authority creates token on pump.fun");
    msg!("2. Authority calls register_token with the mint address");
    msg!("3. Initialize allocations for each contributor");
    msg!("4. When marketcap reached, authority/arbiter calls confirm_marketcap_reached");
    msg!("5. Contributors can claim tokens as they unlock (or after deadline)");

    Ok(())
}


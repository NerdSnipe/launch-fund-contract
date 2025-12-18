// ============================================================================
// MARKET MAKER PROGRAM
// ============================================================================
// A Solana smart contract that manages token distribution to contributors
// based on marketcap-based unlock schedules after a Launch Fund launches.
//
// Option C Architecture - External Token Creation with Marketcap-Based Unlocks:
// - Token is created externally on pump.fun by the authority
// - This contract receives the token mint address after creation
// - Contract manages contributor token distribution based on marketcap unlock
// - Tokens unlock after target marketcap reached OR fallback deadline passes
//
// Lifecycle:
// 1. receive_launch: CPI from Launch Fund, initializes Market Maker
// 2. initialize_contributor_record: Authority stores contributor data on-chain
// 3. register_token: Authority creates token on pump.fun, registers it here
// 4. initialize_allocation: Create allocation (verifies against record)
// 5. confirm_marketcap_reached: Authority/arbiter confirms MC target hit
// 6. claim_tokens: Contributors claim tokens as they unlock
//
// Marketcap-Based Unlock Flow:
// - Contributors cannot claim until marketcap is confirmed OR deadline passes
// - When marketcap is reached, tokens unlock at x% per day
// - If deadline passes without marketcap, 100% unlocks immediately (fallback)
//
// Security Model:
// - Only accepts incoming launches from verified Launch Fund program
// - Contributor records created by authority (source of truth)
// - Allocations verified against on-chain records (prevents manipulation)
// - Contributors can only claim tokens according to unlock schedule
// - Arbiter has limited powers (pause/unpause, confirm marketcap)
//
// See market-maker-contract.md for full specification.
// ============================================================================

use anchor_lang::prelude::*;

// ============================================================================
// SECURITY.TXT
// ============================================================================
// Embedded security contact information for vulnerability disclosure.
// See: https://github.com/neodyme-labs/solana-security-txt
// ============================================================================

#[cfg(not(feature = "no-entrypoint"))]
use solana_security_txt::security_txt;

#[cfg(not(feature = "no-entrypoint"))]
security_txt! {
    name: "Market Maker Contract",
    project_url: "https://token-pumper.fun",
    contacts: "email:sysadmin@token-pumper.fun",
    policy: "https://token-pumper.fun/security-policy",
    preferred_languages: "en",
    source_code: "https://github.com/token-pumper/launch-fund-contract"
}

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;
use state::ReceiveLaunchParams;

declare_id!("B9aFhh4WRw5SHJJNwZxPiF745fkSGuxcAHxwqdzrnbGs");

#[program]
pub mod market_maker_contract {
    use super::*;

    // ========================================================================
    // LAUNCH RECEPTION (CPI Entry Point from Launch Fund)
    // ========================================================================

    /// Receive a launch from the Launch Fund program via CPI.
    /// Initializes the Market Maker state with contributor info and unlock schedule.
    /// The launcher becomes the authority for subsequent operations.
    ///
    /// Status: Pending -> (awaiting contributor records and token registration)
    pub fn receive_launch(
        ctx: Context<ReceiveLaunch>,
        params: ReceiveLaunchParams,
    ) -> Result<()> {
        instructions::receive_launch::handler(ctx, params)
    }

    // ========================================================================
    // CONTRIBUTOR RECORD INITIALIZATION (Authority Action)
    // ========================================================================

    /// Store contributor data on-chain for verification during allocation.
    /// Only the authority can create these records, ensuring data integrity.
    ///
    /// Called by authority for each contributor after receive_launch.
    pub fn initialize_contributor_record(
        ctx: Context<InitializeContributorRecord>,
        wallet: Pubkey,
        sol_amount: u64,
        percentage_bps: u16,
    ) -> Result<()> {
        instructions::initialize_contributor_record::handler(ctx, wallet, sol_amount, percentage_bps)
    }

    // ========================================================================
    // TOKEN REGISTRATION (Authority Action)
    // ========================================================================

    /// Register an externally created token (from pump.fun) and deposit tokens
    /// for distribution to contributors.
    ///
    /// Called by authority after creating the token on pump.fun.
    /// Status: Pending -> TokenRegistered
    pub fn register_token(
        ctx: Context<RegisterToken>,
        tokens_for_distribution: u64,
    ) -> Result<()> {
        instructions::register_token::handler(ctx, tokens_for_distribution)
    }

    // ========================================================================
    // ALLOCATION INITIALIZATION (Permissionless)
    // ========================================================================

    /// Initialize a ContributorAllocation account for a contributor.
    /// Verifies contributor data against on-chain ContributorRecord.
    /// Can be called by anyone (permissionless) since data is verified.
    ///
    /// Once all allocations are initialized:
    /// Status: TokenRegistered -> Active
    pub fn initialize_allocation(ctx: Context<InitializeAllocation>) -> Result<()> {
        instructions::initialize_allocation::handler(ctx)
    }

    // ========================================================================
    // MARKETCAP CONFIRMATION (Authority/Arbiter Action)
    // ========================================================================

    /// Confirm that the target marketcap has been reached on pump.fun.
    /// Called by authority OR arbiter based on off-chain marketcap monitoring.
    /// Triggers the unlock countdown (x% per day from this point).
    ///
    /// Note: If deadline passes without this being called, fallback kicks in
    /// and all tokens become immediately claimable (100%).
    pub fn confirm_marketcap_reached(ctx: Context<ConfirmMarketcapReached>) -> Result<()> {
        instructions::confirm_marketcap_reached::handler(ctx)
    }

    // ========================================================================
    // TOKEN CLAIMS (Contributor Actions)
    // ========================================================================

    /// Claim unlocked tokens based on the marketcap-based unlock schedule.
    /// Contributors can claim multiple times as more tokens unlock.
    ///
    /// Unlock logic:
    /// - If marketcap confirmed: days_since * unlock_percentage_per_day_bps
    /// - If deadline passed: 100% immediately (fallback)
    /// - Otherwise: 0% (nothing claimable yet)
    ///
    /// When all contributors fully claim:
    /// Status: Active -> Completed
    pub fn claim_tokens(ctx: Context<ClaimTokens>) -> Result<()> {
        instructions::claim_tokens::handler(ctx)
    }

    // ========================================================================
    // ARBITER ACTIONS (Future)
    // ========================================================================

    // TODO: Pause market (arbiter only)
    // pub fn arbiter_pause(ctx: Context<ArbiterPause>) -> Result<()>

    // TODO: Unpause market (arbiter only)
    // pub fn arbiter_unpause(ctx: Context<ArbiterUnpause>) -> Result<()>
}

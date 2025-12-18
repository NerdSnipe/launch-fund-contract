// ============================================================================
// MARKET MAKER STATE
// ============================================================================
// Main state account that stores all configuration received from Launch Fund
// and manages the token distribution lifecycle.
//
// Option C Architecture:
// - Token is created externally on pump.fun by the majority holder
// - This contract receives the token mint address after creation
// - Contract manages contributor token distribution based on marketcap unlock schedule
//
// Marketcap-Based Unlock Flow:
// 1. Token launches, contributors cannot claim yet
// 2. Off-chain service monitors marketcap
// 3. Authority/arbiter calls confirm_marketcap_reached when target hit
// 4. Tokens unlock at x% per day starting from confirmation
// 5. Fallback: if deadline passes without MC confirmation, 100% unlocks
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::state::enums::MarketMakerStatus;

// ============================================================================
// UNLOCK SCHEDULE (Marketcap-Based)
// ============================================================================
/// Defines when contributors can claim their tokens based on marketcap.
/// Copied from Launch Fund to maintain consistency.
// ============================================================================
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct UnlockSchedule {
    /// Target marketcap in USD (e.g., 100000 = $100,000)
    /// When this is reached, unlock countdown begins
    pub target_marketcap_usd: u64,

    /// Percentage of tokens that unlock per day after marketcap is reached
    /// In basis points (e.g., 1000 = 10% per day, meaning 100% in 10 days)
    pub unlock_percentage_per_day_bps: u16,

    /// Number of days to wait for marketcap before fallback kicks in
    /// After this many days from launch, 100% tokens unlock regardless of marketcap
    pub deadline_days: u16,
}

impl UnlockSchedule {
    /// Size of UnlockSchedule for account space calculation
    /// u64 (8) + u16 (2) + u16 (2) = 12 bytes
    pub const SIZE: usize = 8 + 2 + 2;
}

// ============================================================================
// CONTRIBUTOR INFO (Incoming from Launch Fund)
// ============================================================================
/// Contributor information received from Launch Fund via CPI.
/// This is the data format used in the receive_launch instruction.
// ============================================================================
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct ContributorInfo {
    /// Contributor's wallet address
    pub wallet: Pubkey,

    /// Their contribution amount in lamports
    pub amount: u64,

    /// Their percentage of the fund in basis points
    pub percentage_bps: u16,
}

impl ContributorInfo {
    /// Size of ContributorInfo for space calculation
    /// Pubkey (32) + u64 (8) + u16 (2) = 42 bytes
    pub const SIZE: usize = 32 + 8 + 2;
}

// ============================================================================
// RECEIVE LAUNCH PARAMS (CPI Input)
// ============================================================================
/// Parameters received from Launch Fund program via CPI.
/// This contains all the data needed to set up the market maker.
// ============================================================================
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct ReceiveLaunchParams {
    /// Token symbol (e.g., "PUMP")
    pub token_symbol: String,

    /// Token name (e.g., "Pump Token")
    pub token_name: String,

    /// Marketcap-based unlock schedule
    /// Defines target marketcap, daily unlock rate, and fallback deadline
    pub unlock_schedule: UnlockSchedule,

    /// Optional metadata URI for token
    pub metadata_uri: Option<String>,

    /// Total SOL amount being transferred (in lamports)
    pub total_amount: u64,

    /// Arbiter address (for ongoing governance)
    pub arbiter: Pubkey,

    /// Number of contributors
    pub contributor_count: u32,

    /// All contributor information
    pub contributors: Vec<ContributorInfo>,
}

// ============================================================================
// MARKET MAKER (Main State Account)
// ============================================================================
/// The primary account storing market maker state and configuration.
/// This is a PDA derived from [b"market_maker", launch_fund_key].
///
/// Lifecycle (Option C - External Token Creation with Marketcap Unlock):
/// 1. Pending: Launch received, awaiting token registration
/// 2. TokenRegistered: Token mint registered, awaiting contributor allocations
/// 3. Active: All allocations initialized, awaiting marketcap or deadline
/// 4. Paused: Frozen by arbiter (optional)
/// 5. Completed: All tokens distributed
///
/// Marketcap-Based Unlock:
/// - Contributors cannot claim until marketcap is confirmed OR deadline passes
/// - When marketcap is reached, tokens unlock at x% per day
/// - If deadline passes without marketcap, 100% unlocks immediately (fallback)
///
/// Security Considerations:
/// - The launch_fund field links back to the originating Launch Fund
/// - Arbiter is inherited from Launch Fund and cannot be changed
/// - Unlock schedule is immutable after initialization
/// - Token mint can only be registered once
/// - Only authority OR arbiter can confirm marketcap reached
// ============================================================================
#[account]
pub struct MarketMaker {
    // === IDENTIFIERS ===
    /// Bump seed for this PDA
    pub bump: u8,

    /// The Launch Fund that created this market maker
    pub launch_fund: Pubkey,

    /// The creator/majority holder who can register the token
    /// (inherited from Launch Fund launcher)
    pub authority: Pubkey,

    // === TOKEN CONFIGURATION ===
    /// Token symbol (max 10 characters) - for verification
    pub token_symbol: String,

    /// Token name (max 32 characters) - for verification
    pub token_name: String,

    /// Optional metadata URI (max 128 characters)
    pub metadata_uri: Option<String>,

    /// Token mint address (set when registered after pump.fun creation)
    pub token_mint: Option<Pubkey>,

    // === MARKETCAP-BASED UNLOCK SCHEDULE ===
    /// Target marketcap in USD (e.g., 100000 = $100,000)
    pub target_marketcap_usd: u64,

    /// Percentage of tokens that unlock per day after marketcap is reached (bps)
    pub unlock_percentage_per_day_bps: u16,

    /// Unix timestamp when the fallback kicks in (created_at + deadline_days * 86400)
    pub marketcap_deadline: i64,

    /// Whether the target marketcap has been confirmed as reached
    pub marketcap_reached: bool,

    /// Unix timestamp when marketcap was confirmed (0 if not yet reached)
    pub marketcap_reached_at: i64,

    // === FINANCIAL STATE ===
    /// Total SOL received from Launch Fund (in lamports)
    pub total_sol_received: u64,

    /// Total tokens allocated to contributors
    /// Set when token is registered (based on tokens deposited)
    pub total_tokens_for_distribution: u64,

    // === GOVERNANCE ===
    /// Arbiter address (inherited from Launch Fund)
    pub arbiter: Pubkey,

    // === STATUS & METADATA ===
    /// Current status of the market maker
    pub status: MarketMakerStatus,

    /// Number of contributors
    pub contributor_count: u32,

    /// Number of contributor allocations initialized
    pub allocations_initialized: u32,

    /// Number of contributors who have fully claimed
    pub fully_claimed_count: u32,

    /// Timestamp when the launch was received
    pub created_at: i64,

    /// Timestamp when token was registered
    pub token_registered_at: i64,

    /// Timestamp of last activity
    pub last_activity: i64,
}

/// Seconds in a day for unlock calculations
pub const SECONDS_PER_DAY: i64 = 86400;

impl MarketMaker {
    /// Calculate the space required for a MarketMaker account
    pub const SPACE: usize = 8 +  // discriminator
        1 +   // bump
        32 +  // launch_fund
        32 +  // authority
        4 + MAX_TOKEN_SYMBOL_LEN +     // token_symbol (String)
        4 + MAX_TOKEN_NAME_LEN +       // token_name (String)
        1 + 4 + MAX_METADATA_URI_LEN + // metadata_uri (Option<String>)
        1 + 32 +  // token_mint (Option<Pubkey>)
        8 +   // target_marketcap_usd
        2 +   // unlock_percentage_per_day_bps
        8 +   // marketcap_deadline
        1 +   // marketcap_reached
        8 +   // marketcap_reached_at
        8 +   // total_sol_received
        8 +   // total_tokens_for_distribution
        32 +  // arbiter
        1 +   // status (enum)
        4 +   // contributor_count
        4 +   // allocations_initialized
        4 +   // fully_claimed_count
        8 +   // created_at
        8 +   // token_registered_at
        8;    // last_activity

    /// Returns true if the signer is the authority
    pub fn is_authority(&self, signer: &Pubkey) -> bool {
        self.authority == *signer
    }

    /// Returns true if the signer is the arbiter
    pub fn is_arbiter(&self, signer: &Pubkey) -> bool {
        self.arbiter == *signer
    }

    /// Returns true if the signer can confirm marketcap reached (authority OR arbiter)
    pub fn can_confirm_marketcap(&self, signer: &Pubkey) -> bool {
        self.is_authority(signer) || self.is_arbiter(signer)
    }

    /// Returns true if token has been registered
    pub fn has_token_registered(&self) -> bool {
        self.token_mint.is_some()
    }

    /// Returns true if all allocations have been initialized
    pub fn all_allocations_initialized(&self) -> bool {
        self.allocations_initialized >= self.contributor_count
    }

    /// Returns true if the market is active (contributors can claim)
    pub fn is_active(&self) -> bool {
        self.status == MarketMakerStatus::Active
    }

    /// Returns true if the market is paused
    pub fn is_paused(&self) -> bool {
        self.status == MarketMakerStatus::Paused
    }

    /// Returns true if the deadline has passed (fallback unlock enabled)
    pub fn deadline_passed(&self, current_time: i64) -> bool {
        current_time >= self.marketcap_deadline
    }

    /// Returns true if any tokens can be claimed (either MC reached or deadline passed)
    pub fn unlocks_started(&self, current_time: i64) -> bool {
        self.marketcap_reached || self.deadline_passed(current_time)
    }

    /// Calculate the total unlocked percentage at a given timestamp
    ///
    /// Logic:
    /// - If marketcap_reached: days_since = (now - marketcap_reached_at) / 86400
    ///   unlocked_bps = min(days_since * unlock_percentage_per_day_bps, 10000)
    /// - Else if deadline passed: unlocked_bps = 10000 (100% fallback)
    /// - Else: unlocked_bps = 0 (nothing claimable yet)
    pub fn calculate_unlocked_percentage_bps(&self, current_time: i64) -> u16 {
        if self.marketcap_reached {
            // Calculate days since marketcap was confirmed
            let seconds_since = current_time.saturating_sub(self.marketcap_reached_at);
            let days_since = seconds_since / SECONDS_PER_DAY;

            // Calculate unlocked percentage (days * daily_rate)
            let unlocked_bps = (days_since as u64)
                .saturating_mul(self.unlock_percentage_per_day_bps as u64);

            // Cap at 100%
            std::cmp::min(unlocked_bps, 10_000) as u16
        } else if self.deadline_passed(current_time) {
            // Fallback: 100% unlocked after deadline
            10_000
        } else {
            // Nothing unlocked yet
            0
        }
    }
}

// ============================================================================
// MARKET MAKER EVENTS
// ============================================================================

use anchor_lang::prelude::*;

/// Emitted when a launch is received from the Launch Fund program
#[event]
pub struct LaunchReceived {
    /// The Market Maker PDA
    pub market_maker: Pubkey,
    /// The Launch Fund that sent this launch
    pub launch_fund: Pubkey,
    /// Token symbol
    pub token_symbol: String,
    /// Token name
    pub token_name: String,
    /// Total SOL received (in lamports)
    pub total_sol_received: u64,
    /// Number of contributors
    pub contributor_count: u32,
    /// Arbiter address
    pub arbiter: Pubkey,
    /// Target marketcap in USD
    pub target_marketcap_usd: u64,
    /// Unlock percentage per day (bps)
    pub unlock_percentage_per_day_bps: u16,
    /// Deadline days for fallback
    pub deadline_days: u16,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when the target marketcap is confirmed as reached
#[event]
pub struct MarketcapConfirmed {
    /// The Market Maker
    pub market_maker: Pubkey,
    /// Target marketcap that was confirmed
    pub target_marketcap_usd: u64,
    /// Who confirmed it (authority or arbiter)
    pub confirmed_by: Pubkey,
    /// Timestamp when confirmed
    pub timestamp: i64,
}

/// Emitted when a contributor record is created (stores Launch Fund data)
#[event]
pub struct ContributorRecordCreated {
    /// The Market Maker
    pub market_maker: Pubkey,
    /// The contributor record PDA
    pub contributor_record: Pubkey,
    /// Contributor wallet
    pub wallet: Pubkey,
    /// Original SOL amount
    pub sol_amount: u64,
    /// Percentage in basis points
    pub percentage_bps: u16,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when a contributor allocation is created
#[event]
pub struct AllocationCreated {
    /// The Market Maker
    pub market_maker: Pubkey,
    /// The allocation PDA
    pub allocation: Pubkey,
    /// Contributor wallet
    pub wallet: Pubkey,
    /// Original SOL amount
    pub sol_amount: u64,
    /// Percentage in basis points
    pub percentage_bps: u16,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when the token mint is registered (created externally on pump.fun)
#[event]
pub struct TokenRegistered {
    /// The Market Maker
    pub market_maker: Pubkey,
    /// Token mint address (from pump.fun)
    pub token_mint: Pubkey,
    /// Tokens deposited for distribution
    pub tokens_for_distribution: u64,
    /// Who registered it
    pub registered_by: Pubkey,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when a contributor claims tokens
#[event]
pub struct TokensClaimed {
    /// The Market Maker
    pub market_maker: Pubkey,
    /// The allocation PDA
    pub allocation: Pubkey,
    /// Contributor wallet
    pub wallet: Pubkey,
    /// Amount claimed
    pub amount_claimed: u64,
    /// Total claimed so far
    pub total_claimed: u64,
    /// Remaining to claim
    pub remaining: u64,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when the market maker is paused
#[event]
pub struct MarketPaused {
    /// The Market Maker
    pub market_maker: Pubkey,
    /// Who paused it
    pub paused_by: Pubkey,
    /// Timestamp
    pub timestamp: i64,
}

/// Emitted when the market maker is unpaused
#[event]
pub struct MarketUnpaused {
    /// The Market Maker
    pub market_maker: Pubkey,
    /// Who unpaused it
    pub unpaused_by: Pubkey,
    /// Timestamp
    pub timestamp: i64,
}

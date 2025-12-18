// ============================================================================
// CONTRIBUTOR RECORD STATE
// ============================================================================
// Stores contributor data received from Launch Fund during receive_launch.
// This serves as the on-chain source of truth for allocation initialization.
//
// Created during receive_launch, consumed during initialize_allocation.
// This ensures only valid contributors with correct amounts can have
// allocations initialized.
// ============================================================================

use anchor_lang::prelude::*;

// ============================================================================
// CONTRIBUTOR RECORD (PDA per contributor)
// ============================================================================
/// Stores the contributor data from Launch Fund.
/// Created during receive_launch for each contributor.
/// Used to verify allocation initialization.
///
/// PDA: [b"contributor_record", market_maker, wallet]
// ============================================================================
#[account]
pub struct ContributorRecord {
    /// Bump seed for this PDA
    pub bump: u8,

    /// Reference to the parent MarketMaker
    pub market_maker: Pubkey,

    /// The contributor's wallet address
    pub wallet: Pubkey,

    /// Original SOL contribution amount (in lamports)
    pub sol_amount: u64,

    /// Percentage of the fund in basis points
    pub percentage_bps: u16,

    /// Whether allocation has been initialized for this contributor
    pub allocation_initialized: bool,

    /// Timestamp when record was created
    pub created_at: i64,
}

impl ContributorRecord {
    /// Calculate the space required for a ContributorRecord account
    pub const SPACE: usize = 8 +  // discriminator
        1 +   // bump
        32 +  // market_maker
        32 +  // wallet
        8 +   // sol_amount
        2 +   // percentage_bps
        1 +   // allocation_initialized
        8;    // created_at

    /// Returns true if allocation has already been initialized
    pub fn is_allocation_initialized(&self) -> bool {
        self.allocation_initialized
    }
}

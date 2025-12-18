// ============================================================================
// CONTRIBUTOR ALLOCATION STATE
// ============================================================================
// Tracks each contributor's token allocation and claim status.
// Created during receive_launch for each contributor.
// ============================================================================

use anchor_lang::prelude::*;
use crate::state::enums::AllocationStatus;

// ============================================================================
// CONTRIBUTOR ALLOCATION (PDA per contributor)
// ============================================================================
/// Tracks a single contributor's allocation and claim status.
/// This is a PDA derived from [b"allocation", market_maker, wallet].
///
/// Created during the receive_launch instruction for each contributor
/// from the Launch Fund.
// ============================================================================
#[account]
pub struct ContributorAllocation {
    /// Bump seed for this PDA
    pub bump: u8,

    /// Reference to the parent MarketMaker
    pub market_maker: Pubkey,

    /// The contributor's wallet address
    pub wallet: Pubkey,

    // === ALLOCATION INFO (from Launch Fund) ===
    /// Original SOL contribution amount (in lamports)
    pub original_sol_amount: u64,

    /// Percentage of the fund in basis points (copied from Launch Fund)
    pub percentage_bps: u16,

    // === TOKEN ALLOCATION ===
    /// Total tokens allocated to this contributor
    /// Calculated as: (percentage_bps / 10000) * tokens_for_contributors
    pub total_tokens_allocated: u64,

    /// Tokens already claimed by contributor
    pub tokens_claimed: u64,

    // === CLAIM TRACKING ===
    /// Last milestone index that was claimed (for efficient claiming)
    pub last_claimed_milestone_index: u8,

    /// Status of this allocation
    pub status: AllocationStatus,

    /// Timestamp when allocation was created
    pub created_at: i64,

    /// Timestamp of last claim
    pub last_claim_at: i64,
}

impl ContributorAllocation {
    /// Calculate the space required for a ContributorAllocation account
    pub const SPACE: usize = 8 +  // discriminator
        1 +   // bump
        32 +  // market_maker
        32 +  // wallet
        8 +   // original_sol_amount
        2 +   // percentage_bps
        8 +   // total_tokens_allocated
        8 +   // tokens_claimed
        1 +   // last_claimed_milestone_index
        1 +   // status (enum)
        8 +   // created_at
        8;    // last_claim_at

    /// Returns true if there are tokens left to claim
    pub fn has_unclaimed_tokens(&self) -> bool {
        self.tokens_claimed < self.total_tokens_allocated
    }

    /// Calculate tokens available to claim based on unlocked milestones
    pub fn calculate_claimable_tokens(&self, unlocked_percentage_bps: u16) -> u64 {
        // Calculate total tokens that should be unlocked
        // (total_allocated * unlocked_percentage) / 10000
        let total_unlocked = (self.total_tokens_allocated as u128)
            .checked_mul(unlocked_percentage_bps as u128)
            .and_then(|n| n.checked_div(10_000))
            .unwrap_or(0) as u64;

        // Subtract already claimed tokens
        total_unlocked.saturating_sub(self.tokens_claimed)
    }

    /// Returns true if allocation is fully claimed
    pub fn is_fully_claimed(&self) -> bool {
        self.status == AllocationStatus::FullyClaimed ||
        self.tokens_claimed >= self.total_tokens_allocated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_claimable_tokens() {
        let allocation = ContributorAllocation {
            bump: 0,
            market_maker: Pubkey::default(),
            wallet: Pubkey::default(),
            original_sol_amount: 30_000_000_000, // 30 SOL
            percentage_bps: 3000, // 30%
            total_tokens_allocated: 30_000_000_000, // 30B tokens
            tokens_claimed: 0,
            last_claimed_milestone_index: 0,
            status: AllocationStatus::Active,
            created_at: 0,
            last_claim_at: 0,
        };

        // 25% unlocked = 7.5B claimable
        assert_eq!(
            allocation.calculate_claimable_tokens(2500),
            7_500_000_000
        );

        // After claiming 5B, with 25% unlocked, 2.5B left
        let allocation_partial_claimed = ContributorAllocation {
            tokens_claimed: 5_000_000_000,
            ..allocation
        };
        assert_eq!(
            allocation_partial_claimed.calculate_claimable_tokens(2500),
            2_500_000_000
        );
    }
}

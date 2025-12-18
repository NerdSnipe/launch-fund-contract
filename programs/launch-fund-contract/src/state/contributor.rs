// ============================================================================
// CONTRIBUTOR STATE
// ============================================================================
// This module contains the Contributor account structure which tracks
// individual contributions to a Launch Fund.
// ============================================================================

use anchor_lang::prelude::*;

// ============================================================================
// CONTRIBUTOR (Separate PDA per contributor)
// ============================================================================
/// Each contributor has their own account to track their stake in a fund.
/// This is a PDA derived from [b"contributor", launch_fund, wallet].
///
/// The contributor account stores:
/// - The amount they have contributed
/// - When they joined and last deposited
/// - Whether they are the original fund creator (for tie-breaking)
///
/// This account is closed when:
/// - The contributor fully withdraws their funds
/// - The contributor claims their refund
// ============================================================================
#[account]
pub struct Contributor {
    /// Bump seed for this contributor's PDA
    pub bump: u8,

    /// Reference to the parent LaunchFund
    pub fund: Pubkey,

    /// The contributor's wallet address
    pub wallet: Pubkey,

    /// Total lamports this contributor has deposited
    /// This is reduced when withdrawals are approved
    pub amount: u64,

    /// Timestamp of first contribution
    pub joined_at: i64,

    /// Timestamp of last deposit
    pub last_deposit_at: i64,

    /// Whether this contributor is the original fund creator
    /// Used for tie-breaking when determining majority holder
    pub is_creator: bool,
}

impl Contributor {
    /// Calculate the space required for a Contributor account
    pub const SPACE: usize = 8 +  // discriminator
        1 +   // bump
        32 +  // fund
        32 +  // wallet
        8 +   // amount
        8 +   // joined_at
        8 +   // last_deposit_at
        1;    // is_creator

    /// Returns true if this contributor has any funds in the pool
    pub fn has_balance(&self) -> bool {
        self.amount > 0
    }

    /// Returns true if this contributor belongs to the specified fund
    pub fn belongs_to_fund(&self, fund: &Pubkey) -> bool {
        self.fund == *fund
    }

    /// Calculate this contributor's percentage of the total fund
    /// Returns basis points (10000 = 100%)
    ///
    /// # Arguments
    /// * `total_funds` - The total lamports in the fund
    ///
    /// # Returns
    /// The percentage as basis points, or 0 if total_funds is 0
    pub fn calculate_percentage_bps(&self, total_funds: u64) -> u16 {
        if total_funds == 0 {
            return 0;
        }

        // Use u128 for intermediate calculation to prevent overflow
        // (amount * 10000) / total_funds
        let percentage = (self.amount as u128)
            .checked_mul(10_000)
            .and_then(|n| n.checked_div(total_funds as u128))
            .unwrap_or(0);

        // Cap at 10000 (100%) to handle any rounding edge cases
        std::cmp::min(percentage as u16, 10_000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_percentage_bps() {
        let contributor = Contributor {
            bump: 0,
            fund: Pubkey::default(),
            wallet: Pubkey::default(),
            amount: 30_000_000_000, // 30 SOL
            joined_at: 0,
            last_deposit_at: 0,
            is_creator: false,
        };

        // 30 out of 100 = 30%
        let total = 100_000_000_000; // 100 SOL
        assert_eq!(contributor.calculate_percentage_bps(total), 3000);

        // Edge case: 0 total
        assert_eq!(contributor.calculate_percentage_bps(0), 0);

        // Edge case: 100%
        let single_contributor = Contributor {
            amount: 50_000_000_000,
            ..contributor
        };
        assert_eq!(single_contributor.calculate_percentage_bps(50_000_000_000), 10000);
    }
}

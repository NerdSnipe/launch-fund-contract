// ============================================================================
// MAJORITY HOLDER UTILITIES
// ============================================================================
// This module contains helper functions for determining and updating the
// majority holder of a Launch Fund.
//
// RULES:
// 1. The contributor with the highest amount is the majority holder
// 2. In case of a tie:
//    a. If the creator is one of the tied parties, creator wins
//    b. Otherwise, the current holder retains position (first-to-reach wins)
// 3. Majority holder is updated after every deposit and withdrawal approval
// ============================================================================

use anchor_lang::prelude::*;
use crate::state::{LaunchFund, Contributor};
use crate::errors::LaunchFundError;

/// Result of a majority holder update operation
#[derive(Debug, PartialEq)]
pub struct MajorityHolderUpdate {
    /// Whether the majority holder changed
    pub changed: bool,
    /// The previous majority holder (if changed)
    pub previous_holder: Option<Pubkey>,
    /// The new/current majority holder
    pub current_holder: Pubkey,
    /// The current majority holder's amount
    pub current_amount: u64,
}

// ============================================================================
// UPDATE AFTER DEPOSIT
// ============================================================================
/// Updates the majority holder after a deposit.
/// Called after contributor.amount has been updated.
///
/// # Arguments
/// * `fund` - The LaunchFund account (mutable)
/// * `contributor` - The Contributor who just deposited
///
/// # Returns
/// MajorityHolderUpdate with information about whether holder changed
///
/// # Logic
/// 1. If depositor has more than current majority holder -> they become new holder
/// 2. If tie with current holder and depositor is creator -> creator wins
/// 3. Otherwise, current holder retains position
// ============================================================================
pub fn update_majority_holder_after_deposit(
    fund: &mut LaunchFund,
    contributor: &Contributor,
) -> MajorityHolderUpdate {
    let previous_holder = fund.current_majority_holder;
    let previous_amount = fund.majority_holder_amount;

    if contributor.amount > previous_amount {
        // Clear winner - this contributor has the most
        fund.current_majority_holder = contributor.wallet;
        fund.majority_holder_amount = contributor.amount;

        MajorityHolderUpdate {
            changed: previous_holder != contributor.wallet,
            previous_holder: if previous_holder != contributor.wallet {
                Some(previous_holder)
            } else {
                None
            },
            current_holder: contributor.wallet,
            current_amount: contributor.amount,
        }
    } else if contributor.amount == previous_amount
        && contributor.wallet != previous_holder
    {
        // Tie scenario - check if depositor is creator
        if contributor.is_creator {
            // Creator wins ties
            fund.current_majority_holder = contributor.wallet;
            // Amount stays the same (it's a tie)

            MajorityHolderUpdate {
                changed: true,
                previous_holder: Some(previous_holder),
                current_holder: contributor.wallet,
                current_amount: contributor.amount,
            }
        } else {
            // Current holder retains position (first-to-reach wins)
            MajorityHolderUpdate {
                changed: false,
                previous_holder: None,
                current_holder: previous_holder,
                current_amount: previous_amount,
            }
        }
    } else {
        // No change - current holder still has the most
        MajorityHolderUpdate {
            changed: false,
            previous_holder: None,
            current_holder: fund.current_majority_holder,
            current_amount: fund.majority_holder_amount,
        }
    }
}

// ============================================================================
// UPDATE AFTER WITHDRAWAL
// ============================================================================
/// Updates the majority holder after a withdrawal is approved.
/// This is more complex because the withdrawer might have been the majority holder.
///
/// # Arguments
/// * `fund` - The LaunchFund account (mutable)
/// * `withdrawn_contributor` - The Contributor who withdrew (after amount update)
/// * `potential_new_majority` - Optional account of potential new majority holder
///
/// # Returns
/// Result containing MajorityHolderUpdate
///
/// # Security Note
/// If the withdrawer was the majority holder and we don't have a valid candidate,
/// this will keep the withdrawer as majority holder at their new (lower) amount.
/// The frontend should always provide the current highest contributor.
// ============================================================================
pub fn update_majority_holder_after_withdrawal(
    fund: &mut LaunchFund,
    withdrawn_contributor: &Contributor,
    potential_new_majority: Option<&Contributor>,
) -> Result<MajorityHolderUpdate> {
    let previous_holder = fund.current_majority_holder;
    let was_majority_holder = previous_holder == withdrawn_contributor.wallet;

    // If the withdrawer wasn't the majority holder, check if they now have more
    if !was_majority_holder {
        // Withdrawer wasn't majority holder - no change needed
        // (withdrawal only decreases their amount, can't become majority)
        return Ok(MajorityHolderUpdate {
            changed: false,
            previous_holder: None,
            current_holder: fund.current_majority_holder,
            current_amount: fund.majority_holder_amount,
        });
    }

    // Withdrawer WAS the majority holder - need to check if they still are
    // Update their amount in the fund state
    fund.majority_holder_amount = withdrawn_contributor.amount;

    // If no candidate provided, keep withdrawer as majority holder
    // (they might still have the most, or fund might have only one contributor)
    let Some(candidate) = potential_new_majority else {
        return Ok(MajorityHolderUpdate {
            changed: false,
            previous_holder: None,
            current_holder: withdrawn_contributor.wallet,
            current_amount: withdrawn_contributor.amount,
        });
    };

    // Validate candidate belongs to the same fund as the withdrawn contributor
    require!(
        candidate.fund == withdrawn_contributor.fund,
        LaunchFundError::ContributorFundMismatch
    );

    // Compare candidate with withdrawn contributor
    if candidate.amount > withdrawn_contributor.amount {
        // Candidate has more - they become new majority holder
        fund.current_majority_holder = candidate.wallet;
        fund.majority_holder_amount = candidate.amount;

        Ok(MajorityHolderUpdate {
            changed: true,
            previous_holder: Some(previous_holder),
            current_holder: candidate.wallet,
            current_amount: candidate.amount,
        })
    } else if candidate.amount == withdrawn_contributor.amount
        && candidate.wallet != withdrawn_contributor.wallet
    {
        // Tie - check creator privilege
        if candidate.is_creator && !withdrawn_contributor.is_creator {
            // Candidate is creator and wins tie
            fund.current_majority_holder = candidate.wallet;
            fund.majority_holder_amount = candidate.amount;

            Ok(MajorityHolderUpdate {
                changed: true,
                previous_holder: Some(previous_holder),
                current_holder: candidate.wallet,
                current_amount: candidate.amount,
            })
        } else if withdrawn_contributor.is_creator {
            // Withdrawer is creator and retains position in tie
            Ok(MajorityHolderUpdate {
                changed: false,
                previous_holder: None,
                current_holder: withdrawn_contributor.wallet,
                current_amount: withdrawn_contributor.amount,
            })
        } else {
            // Neither is creator - current holder (withdrawer) retains
            Ok(MajorityHolderUpdate {
                changed: false,
                previous_holder: None,
                current_holder: withdrawn_contributor.wallet,
                current_amount: withdrawn_contributor.amount,
            })
        }
    } else {
        // Withdrawer still has more - they remain majority holder
        Ok(MajorityHolderUpdate {
            changed: false,
            previous_holder: None,
            current_holder: withdrawn_contributor.wallet,
            current_amount: withdrawn_contributor.amount,
        })
    }
}

// ============================================================================
// FIND NEW MAJORITY HOLDER (Full recalculation)
// ============================================================================
/// Finds the contributor with the highest amount from a list.
/// Used when we need to completely recalculate the majority holder.
///
/// # Arguments
/// * `contributors` - Slice of Contributor references
/// * `fund_creator` - The fund creator's pubkey (for tie-breaking)
///
/// # Returns
/// Option containing (wallet, amount, is_creator) of the majority holder
///
/// # Note
/// This function is used when we have access to multiple contributor accounts
/// (e.g., during launch when all contributors are passed as remaining accounts)
// ============================================================================
pub fn find_majority_holder(
    contributors: &[&Contributor],
    fund_creator: &Pubkey,
) -> Option<(Pubkey, u64, bool)> {
    if contributors.is_empty() {
        return None;
    }

    let mut majority_wallet = contributors[0].wallet;
    let mut majority_amount = contributors[0].amount;
    let mut majority_is_creator = contributors[0].wallet == *fund_creator;

    for contributor in contributors.iter().skip(1) {
        let is_creator = contributor.wallet == *fund_creator;

        if contributor.amount > majority_amount {
            majority_wallet = contributor.wallet;
            majority_amount = contributor.amount;
            majority_is_creator = is_creator;
        } else if contributor.amount == majority_amount && is_creator && !majority_is_creator {
            // Tie goes to creator
            majority_wallet = contributor.wallet;
            majority_is_creator = true;
        }
    }

    Some((majority_wallet, majority_amount, majority_is_creator))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_contributor(wallet: Pubkey, amount: u64, is_creator: bool, fund: Pubkey) -> Contributor {
        Contributor {
            bump: 0,
            fund,
            wallet,
            amount,
            joined_at: 0,
            last_deposit_at: 0,
            is_creator,
        }
    }

    #[test]
    fn test_deposit_becomes_majority() {
        let fund_key = Pubkey::new_unique();
        let alice = Pubkey::new_unique();
        let bob = Pubkey::new_unique();

        let mut fund = LaunchFund {
            bump: 0,
            vault_bump: 0,
            project_name: "Test".to_string(),
            description: "".to_string(),
            platform_url: "".to_string(),
            creator: alice,
            arbiter: Pubkey::new_unique(),
            platform_fee_wallet: Pubkey::new_unique(),
            proposed_launch_params: None,
            launch_params_proposer: None,
            approved_launch_params: None,
            status: crate::state::FundStatus::Open,
            total_funds: 100,
            withdrawal_fee_bps: 500,
            contributor_count: 1,
            current_majority_holder: alice,
            majority_holder_amount: 60,
            created_at: 0,
            last_activity: 0,
            arbiter_initiated_refund: false,
        };

        // Bob deposits more than Alice
        let bob_contributor = make_contributor(bob, 70, false, fund_key);
        let update = update_majority_holder_after_deposit(&mut fund, &bob_contributor);

        assert!(update.changed);
        assert_eq!(update.current_holder, bob);
        assert_eq!(update.current_amount, 70);
        assert_eq!(fund.current_majority_holder, bob);
    }

    #[test]
    fn test_creator_wins_tie() {
        let fund_key = Pubkey::new_unique();
        let creator = Pubkey::new_unique();
        let other = Pubkey::new_unique();

        let mut fund = LaunchFund {
            bump: 0,
            vault_bump: 0,
            project_name: "Test".to_string(),
            description: "".to_string(),
            platform_url: "".to_string(),
            creator,
            arbiter: Pubkey::new_unique(),
            platform_fee_wallet: Pubkey::new_unique(),
            proposed_launch_params: None,
            launch_params_proposer: None,
            approved_launch_params: None,
            status: crate::state::FundStatus::Open,
            total_funds: 100,
            withdrawal_fee_bps: 500,
            contributor_count: 2,
            current_majority_holder: other,
            majority_holder_amount: 50,
            created_at: 0,
            last_activity: 0,
            arbiter_initiated_refund: false,
        };

        // Creator deposits same amount - should win tie
        let creator_contributor = make_contributor(creator, 50, true, fund_key);
        let update = update_majority_holder_after_deposit(&mut fund, &creator_contributor);

        assert!(update.changed);
        assert_eq!(update.current_holder, creator);
        assert_eq!(fund.current_majority_holder, creator);
    }
}

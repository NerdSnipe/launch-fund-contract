// ============================================================================
// VALIDATION UTILITIES
// ============================================================================
// This module contains helper functions for validating input data.
// All validation functions return Result<(), LaunchFundError>.
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::state::UnlockSchedule;

// ============================================================================
// STRING VALIDATION
// ============================================================================

/// Validates project name meets requirements
/// - Not empty
/// - Not longer than MAX_PROJECT_NAME_LEN (32 chars)
pub fn validate_project_name(name: &str) -> Result<()> {
    require!(!name.is_empty(), LaunchFundError::EmptyProjectName);
    require!(
        name.len() <= MAX_PROJECT_NAME_LEN,
        LaunchFundError::ProjectNameTooLong
    );
    Ok(())
}

/// Validates description meets requirements
/// - Not longer than MAX_DESCRIPTION_LEN (256 chars)
/// - Can be empty
pub fn validate_description(description: &str) -> Result<()> {
    require!(
        description.len() <= MAX_DESCRIPTION_LEN,
        LaunchFundError::DescriptionTooLong
    );
    Ok(())
}

/// Validates platform URL meets requirements
/// - Not longer than MAX_PLATFORM_URL_LEN (128 chars)
/// - Can be empty
pub fn validate_platform_url(url: &str) -> Result<()> {
    require!(
        url.len() <= MAX_PLATFORM_URL_LEN,
        LaunchFundError::PlatformUrlTooLong
    );
    Ok(())
}

/// Validates token symbol meets requirements
/// - Not empty
/// - Not longer than MAX_TOKEN_SYMBOL_LEN (10 chars)
pub fn validate_token_symbol(symbol: &str) -> Result<()> {
    require!(!symbol.is_empty(), LaunchFundError::EmptyTokenSymbol);
    require!(
        symbol.len() <= MAX_TOKEN_SYMBOL_LEN,
        LaunchFundError::TokenSymbolTooLong
    );
    Ok(())
}

/// Validates token name meets requirements
/// - Not empty
/// - Not longer than MAX_TOKEN_NAME_LEN (32 chars)
pub fn validate_token_name(name: &str) -> Result<()> {
    require!(!name.is_empty(), LaunchFundError::EmptyTokenName);
    require!(
        name.len() <= MAX_TOKEN_NAME_LEN,
        LaunchFundError::TokenNameTooLong
    );
    Ok(())
}

/// Validates metadata URI meets requirements
/// - Not longer than MAX_METADATA_URI_LEN (128 chars)
/// - Can be None
pub fn validate_metadata_uri(uri: &Option<String>) -> Result<()> {
    if let Some(ref u) = uri {
        require!(
            u.len() <= MAX_METADATA_URI_LEN,
            LaunchFundError::MetadataUriTooLong
        );
    }
    Ok(())
}

// ============================================================================
// FEE VALIDATION
// ============================================================================

/// Validates withdrawal fee is within acceptable range
/// - Must be <= MAX_WITHDRAWAL_FEE_BPS (5000 = 50%)
pub fn validate_withdrawal_fee(fee_bps: u16) -> Result<()> {
    require!(
        fee_bps <= MAX_WITHDRAWAL_FEE_BPS,
        LaunchFundError::FeeTooHigh
    );
    Ok(())
}

// ============================================================================
// AMOUNT VALIDATION
// ============================================================================

/// Validates initial deposit meets minimum requirements
/// - Must be greater than zero
/// - Must meet minimum deposit amount
pub fn validate_initial_deposit(amount: u64) -> Result<()> {
    require!(amount > 0, LaunchFundError::ZeroInitialDeposit);
    require!(amount >= MIN_DEPOSIT_AMOUNT, LaunchFundError::DepositTooSmall);
    Ok(())
}

/// Validates deposit amount meets minimum requirements
/// - Must be >= MIN_DEPOSIT_AMOUNT (prevents dust attacks)
pub fn validate_deposit_amount(amount: u64) -> Result<()> {
    require!(amount > 0, LaunchFundError::ZeroDeposit);
    require!(amount >= MIN_DEPOSIT_AMOUNT, LaunchFundError::DepositTooSmall);
    Ok(())
}

/// Validates withdrawal amount is greater than zero and within balance
pub fn validate_withdrawal_amount(amount: u64, balance: u64) -> Result<()> {
    require!(amount > 0, LaunchFundError::ZeroWithdrawal);
    require!(
        amount <= balance,
        LaunchFundError::InsufficientContributorBalance
    );
    Ok(())
}

// ============================================================================
// UNLOCK SCHEDULE VALIDATION (Marketcap-Based)
// ============================================================================

/// Validates marketcap-based unlock schedule meets all requirements:
/// - target_marketcap_usd > 0
/// - unlock_percentage_per_day_bps > 0 and <= 10000 (max 100% per day)
/// - deadline_days > 0 and <= MAX_DEADLINE_DAYS
pub fn validate_unlock_schedule(schedule: &UnlockSchedule) -> Result<()> {
    // Check target marketcap is set
    require!(
        schedule.target_marketcap_usd > 0,
        LaunchFundError::ZeroTargetMarketcap
    );

    // Check unlock percentage per day is set
    require!(
        schedule.unlock_percentage_per_day_bps > 0,
        LaunchFundError::ZeroUnlockPercentagePerDay
    );

    // Check unlock percentage per day doesn't exceed 100%
    require!(
        schedule.unlock_percentage_per_day_bps <= BPS_DENOMINATOR,
        LaunchFundError::UnlockPercentagePerDayTooHigh
    );

    // Check deadline days is set
    require!(
        schedule.deadline_days > 0,
        LaunchFundError::ZeroDeadlineDays
    );

    // Check deadline days doesn't exceed maximum
    require!(
        schedule.deadline_days <= MAX_DEADLINE_DAYS,
        LaunchFundError::DeadlineDaysTooLong
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_project_name() {
        // Valid names
        assert!(validate_project_name("Test Project").is_ok());
        assert!(validate_project_name("A").is_ok());
        assert!(validate_project_name(&"x".repeat(32)).is_ok());

        // Invalid names
        assert!(validate_project_name("").is_err());
        assert!(validate_project_name(&"x".repeat(33)).is_err());
    }

    #[test]
    fn test_validate_unlock_schedule() {
        // Valid schedule - reasonable marketcap params
        let valid = UnlockSchedule {
            target_marketcap_usd: 100_000,       // $100k target
            unlock_percentage_per_day_bps: 1000, // 10% per day
            deadline_days: 30,                   // 30 day fallback
        };
        assert!(validate_unlock_schedule(&valid).is_ok());

        // Valid - edge case: 100% per day (instant unlock after MC reached)
        let instant = UnlockSchedule {
            target_marketcap_usd: 50_000,
            unlock_percentage_per_day_bps: 10000, // 100% per day
            deadline_days: 7,
        };
        assert!(validate_unlock_schedule(&instant).is_ok());

        // Valid - max deadline days
        let max_deadline = UnlockSchedule {
            target_marketcap_usd: 1_000_000,
            unlock_percentage_per_day_bps: 500, // 5% per day
            deadline_days: MAX_DEADLINE_DAYS,   // 365 days
        };
        assert!(validate_unlock_schedule(&max_deadline).is_ok());

        // Invalid - zero target marketcap
        let zero_mc = UnlockSchedule {
            target_marketcap_usd: 0,
            unlock_percentage_per_day_bps: 1000,
            deadline_days: 30,
        };
        assert!(validate_unlock_schedule(&zero_mc).is_err());

        // Invalid - zero unlock percentage
        let zero_pct = UnlockSchedule {
            target_marketcap_usd: 100_000,
            unlock_percentage_per_day_bps: 0,
            deadline_days: 30,
        };
        assert!(validate_unlock_schedule(&zero_pct).is_err());

        // Invalid - unlock percentage too high (>100%)
        let too_high_pct = UnlockSchedule {
            target_marketcap_usd: 100_000,
            unlock_percentage_per_day_bps: 10001, // 100.01%
            deadline_days: 30,
        };
        assert!(validate_unlock_schedule(&too_high_pct).is_err());

        // Invalid - zero deadline days
        let zero_deadline = UnlockSchedule {
            target_marketcap_usd: 100_000,
            unlock_percentage_per_day_bps: 1000,
            deadline_days: 0,
        };
        assert!(validate_unlock_schedule(&zero_deadline).is_err());

        // Invalid - deadline too long
        let too_long = UnlockSchedule {
            target_marketcap_usd: 100_000,
            unlock_percentage_per_day_bps: 1000,
            deadline_days: MAX_DEADLINE_DAYS + 1, // 366 days
        };
        assert!(validate_unlock_schedule(&too_long).is_err());
    }
}

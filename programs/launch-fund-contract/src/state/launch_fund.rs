// ============================================================================
// LAUNCH FUND STATE
// ============================================================================
// This module contains the main LaunchFund account structure along with
// related structs for launch parameters and unlock schedules.
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::state::enums::FundStatus;

// ============================================================================
// UNLOCK SCHEDULE (Marketcap-Based)
// ============================================================================
/// Defines when contributors can claim their tokens based on marketcap.
///
/// Flow:
/// 1. Token launches on pump.fun
/// 2. Off-chain service monitors marketcap
/// 3. When target_marketcap_usd is reached, authority/arbiter confirms on-chain
/// 4. Tokens unlock at unlock_percentage_per_day_bps rate starting from confirmation
/// 5. Fallback: If marketcap not reached within deadline_days, 100% unlocks anyway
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
// LAUNCH PARAMS
// ============================================================================
/// Parameters required for launching the fund to the Market-Maker program.
/// These must be proposed by the creator or majority holder and approved
/// by the other party (unless the same person holds both roles).
// ============================================================================
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, Debug)]
pub struct LaunchParams {
    /// Token symbol (e.g., "PUMP") - max 10 characters
    pub token_symbol: String,

    /// Token name (e.g., "Pump Token") - max 32 characters
    pub token_name: String,

    /// Marketcap-based unlock schedule
    /// Defines target marketcap, daily unlock rate, and fallback deadline
    pub unlock_schedule: UnlockSchedule,

    /// Optional: URI for token metadata (max 128 characters)
    pub metadata_uri: Option<String>,
}

impl LaunchParams {
    /// Maximum size of LaunchParams for account space calculation
    pub const MAX_SIZE: usize =
        4 + MAX_TOKEN_SYMBOL_LEN +    // token_symbol (String: 4 byte prefix + content)
        4 + MAX_TOKEN_NAME_LEN +      // token_name (String: 4 byte prefix + content)
        UnlockSchedule::SIZE +        // unlock_schedule (struct, not Vec)
        1 + 4 + MAX_METADATA_URI_LEN; // metadata_uri (Option: 1 byte + String)
}

// ============================================================================
// LAUNCH FUND (Main State Account)
// ============================================================================
/// The primary account storing all fund configuration and state.
/// This is a PDA derived from [b"launch_fund", creator, project_name].
///
/// Security Considerations:
/// - The arbiter is set at initialization and cannot be changed
/// - The creator has tie-breaker privileges for majority holder determination
/// - Launch destination is verified via CPI to prevent fund misdirection
// ============================================================================
#[account]
pub struct LaunchFund {
    // === IDENTIFIERS ===
    /// Unique bump seed for the fund's PDA
    pub bump: u8,

    /// Unique bump seed for the vault PDA
    pub vault_bump: u8,

    // === METADATA ===
    /// Project code-name (max 32 characters)
    pub project_name: String,

    /// Project description (max 256 characters)
    pub description: String,

    /// URL to the platform's launch view page (max 128 characters)
    pub platform_url: String,

    // === KEY ADDRESSES ===
    /// The address that created this fund (has tie-breaker privileges)
    pub creator: Pubkey,

    /// The platform's arbiter address (set at initialization, immutable)
    /// The arbiter can approve withdrawals, pause/unpause, and force refunds
    /// but CANNOT launch or redirect funds anywhere except back to contributors
    pub arbiter: Pubkey,

    /// Platform fee wallet - receives 60% of withdrawal fees
    pub platform_fee_wallet: Pubkey,

    // === LAUNCH CONFIGURATION (requires dual approval) ===
    /// Proposed launch parameters (pending approval)
    pub proposed_launch_params: Option<LaunchParams>,

    /// Who proposed the launch parameters
    pub launch_params_proposer: Option<Pubkey>,

    /// Approved launch parameters (after dual signature)
    pub approved_launch_params: Option<LaunchParams>,

    // === FUND STATE ===
    /// Current status of the fund
    pub status: FundStatus,

    /// Total lamports currently in the vault
    pub total_funds: u64,

    /// Withdrawal fee percentage (basis points, e.g., 500 = 5%)
    pub withdrawal_fee_bps: u16,

    /// Number of active contributors
    pub contributor_count: u32,

    /// Current majority holder address
    pub current_majority_holder: Pubkey,

    /// Current majority holder's contribution amount
    pub majority_holder_amount: u64,

    /// Timestamp when fund was created
    pub created_at: i64,

    /// Timestamp of last activity
    pub last_activity: i64,

    /// Whether the refund was initiated by the arbiter (applies 0.5% fee on claims)
    pub arbiter_initiated_refund: bool,
}

impl LaunchFund {
    /// Calculate the space required for a LaunchFund account
    pub const SPACE: usize = 8 +  // discriminator
        1 +   // bump
        1 +   // vault_bump
        4 + MAX_PROJECT_NAME_LEN +    // project_name (String)
        4 + MAX_DESCRIPTION_LEN +     // description (String)
        4 + MAX_PLATFORM_URL_LEN +    // platform_url (String)
        32 +  // creator
        32 +  // arbiter
        32 +  // platform_fee_wallet
        1 + LaunchParams::MAX_SIZE +  // proposed_launch_params (Option)
        1 + 32 +  // launch_params_proposer (Option<Pubkey>)
        1 + LaunchParams::MAX_SIZE +  // approved_launch_params (Option)
        1 +   // status (enum - 1 byte)
        8 +   // total_funds
        2 +   // withdrawal_fee_bps
        4 +   // contributor_count
        32 +  // current_majority_holder
        8 +   // majority_holder_amount
        8 +   // created_at
        8 +   // last_activity
        1;    // arbiter_initiated_refund

    /// Returns true if the signer is authorized to perform majority holder actions
    pub fn is_majority_holder(&self, signer: &Pubkey) -> bool {
        self.current_majority_holder == *signer
    }

    /// Returns true if the signer is the arbiter
    pub fn is_arbiter(&self, signer: &Pubkey) -> bool {
        self.arbiter == *signer
    }

    /// Returns true if the signer is the creator
    pub fn is_creator(&self, signer: &Pubkey) -> bool {
        self.creator == *signer
    }

    /// Returns true if the signer is authorized to propose/approve launch params
    /// (must be either creator or majority holder)
    pub fn can_manage_launch_params(&self, signer: &Pubkey) -> bool {
        self.is_creator(signer) || self.is_majority_holder(signer)
    }

    /// Returns true if launch parameters have been approved
    pub fn has_approved_launch_params(&self) -> bool {
        self.approved_launch_params.is_some()
    }

    /// Returns true if there's a pending launch params proposal
    pub fn has_pending_launch_params(&self) -> bool {
        self.proposed_launch_params.is_some()
    }
}

// ============================================================================
// CPI DATA STRUCTURES
// ============================================================================
// These structs are used when calling the Market-Maker program via CPI.
// ============================================================================

/// Data passed to the Market-Maker program when launching
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct ReceiveLaunchParams {
    /// Token symbol
    pub token_symbol: String,

    /// Token name
    pub token_name: String,

    /// Marketcap-based unlock schedule
    pub unlock_schedule: UnlockSchedule,

    /// Optional metadata URI
    pub metadata_uri: Option<String>,

    /// Total SOL amount being transferred
    pub total_amount: u64,

    /// Arbiter address (for market-maker governance)
    pub arbiter: Pubkey,

    /// Number of contributors
    pub contributor_count: u32,
}

/// Contributor info passed to Market-Maker during launch
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct ContributorInfo {
    /// Contributor's wallet address
    pub wallet: Pubkey,

    /// Their contribution amount in lamports
    pub amount: u64,

    /// Their percentage of the fund in basis points (calculated)
    pub percentage_bps: u16,
}

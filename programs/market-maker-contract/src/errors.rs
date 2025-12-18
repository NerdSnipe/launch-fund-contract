// ============================================================================
// MARKET MAKER ERRORS
// ============================================================================

use anchor_lang::prelude::*;

#[error_code]
pub enum MarketMakerError {
    // ========================================================================
    // AUTHORIZATION ERRORS (6000-6099)
    // ========================================================================
    #[msg("Unauthorized: caller is not the Launch Fund program")]
    UnauthorizedCaller,

    #[msg("Unauthorized: caller is not the arbiter")]
    NotArbiter,

    #[msg("Unauthorized: caller is not the authority")]
    NotAuthority,

    #[msg("Unauthorized: caller is not the allocation owner")]
    NotAllocationOwner,

    #[msg("Unauthorized: caller is not authorized to confirm marketcap")]
    NotAuthorizedToConfirm,

    // ========================================================================
    // VALIDATION ERRORS (6100-6199)
    // ========================================================================
    #[msg("Invalid token symbol: too long or empty")]
    InvalidTokenSymbol,

    #[msg("Invalid token name: too long or empty")]
    InvalidTokenName,

    #[msg("Invalid metadata URI: too long")]
    InvalidMetadataUri,

    #[msg("Invalid unlock schedule: empty or exceeds maximum milestones")]
    InvalidUnlockSchedule,

    #[msg("Invalid unlock schedule: percentages must sum to 100%")]
    UnlockScheduleNotComplete,

    #[msg("Invalid unlock schedule: timestamps must be in chronological order")]
    UnlockScheduleNotChronological,

    #[msg("Invalid contributor count: mismatch between count and provided data")]
    ContributorCountMismatch,

    #[msg("Invalid contributor data: empty contributor list")]
    EmptyContributorList,

    #[msg("Invalid contributor percentages: must sum to 100%")]
    ContributorPercentagesMismatch,

    #[msg("Total amount cannot be zero")]
    ZeroTotalAmount,

    #[msg("Too many contributors")]
    TooManyContributors,

    // ========================================================================
    // STATE ERRORS (6200-6299)
    // ========================================================================
    #[msg("Market maker is not in expected status")]
    InvalidStatus,

    #[msg("Market maker is paused")]
    MarketPaused,

    #[msg("Market maker already initialized")]
    AlreadyInitialized,

    #[msg("Token not yet registered")]
    TokenNotRegistered,

    #[msg("Token already registered")]
    TokenAlreadyRegistered,

    #[msg("Token amount cannot be zero")]
    ZeroTokenAmount,

    #[msg("Insufficient token balance")]
    InsufficientTokenBalance,

    #[msg("Allocation already initialized")]
    AllocationAlreadyInitialized,

    #[msg("Not all allocations initialized")]
    AllocationsNotComplete,

    #[msg("Contributor record does not match market maker")]
    ContributorRecordMismatch,

    #[msg("Marketcap has already been confirmed")]
    MarketcapAlreadyConfirmed,

    // ========================================================================
    // CLAIM ERRORS (6300-6399)
    // ========================================================================
    #[msg("No tokens available to claim")]
    NoTokensToClaim,

    #[msg("Allocation already fully claimed")]
    AllocationFullyClaimed,

    #[msg("Claim amount exceeds available balance")]
    InsufficientClaimableBalance,

    // ========================================================================
    // ARITHMETIC ERRORS (6400-6499)
    // ========================================================================
    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,

    #[msg("Arithmetic underflow")]
    ArithmeticUnderflow,
}

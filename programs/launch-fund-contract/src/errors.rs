// ============================================================================
// ERROR CODES
// ============================================================================
// This module contains all custom error codes for the Launch Fund program.
// Each error includes a descriptive message for debugging and user feedback.
// ============================================================================

use anchor_lang::prelude::*;

#[error_code]
pub enum LaunchFundError {
    // ========================================================================
    // VALIDATION ERRORS (6000-6099)
    // ========================================================================

    #[msg("Project name exceeds maximum length of 32 characters")]
    ProjectNameTooLong,

    #[msg("Description exceeds maximum length of 256 characters")]
    DescriptionTooLong,

    #[msg("Platform URL exceeds maximum length of 128 characters")]
    PlatformUrlTooLong,

    #[msg("Token symbol exceeds maximum length of 10 characters")]
    TokenSymbolTooLong,

    #[msg("Token name exceeds maximum length of 32 characters")]
    TokenNameTooLong,

    #[msg("Metadata URI exceeds maximum length of 128 characters")]
    MetadataUriTooLong,

    #[msg("Withdrawal fee cannot exceed 50% (5000 basis points)")]
    FeeTooHigh,

    #[msg("Deposit amount is below minimum required")]
    DepositTooSmall,

    #[msg("Initial deposit must be greater than zero")]
    ZeroInitialDeposit,

    #[msg("Deposit amount must be greater than zero")]
    ZeroDeposit,

    #[msg("Withdrawal amount must be greater than zero")]
    ZeroWithdrawal,

    #[msg("Project name cannot be empty")]
    EmptyProjectName,

    #[msg("Token symbol cannot be empty")]
    EmptyTokenSymbol,

    #[msg("Token name cannot be empty")]
    EmptyTokenName,

    // ========================================================================
    // STATUS ERRORS (6100-6199)
    // ========================================================================

    #[msg("Fund is not in Open status")]
    FundNotOpen,

    #[msg("Fund is not in Open or Paused status")]
    FundNotOpenOrPaused,

    #[msg("Fund is not in Refunding status")]
    FundNotRefunding,

    #[msg("Fund is paused - only deposits allowed")]
    FundPaused,

    #[msg("Fund is in a terminal state and cannot be modified")]
    FundTerminal,

    #[msg("Fund is already paused")]
    FundAlreadyPaused,

    #[msg("Fund is not paused")]
    FundNotPaused,

    // ========================================================================
    // AUTHORIZATION ERRORS (6200-6299)
    // ========================================================================

    #[msg("Only the majority holder can perform this action")]
    NotMajorityHolder,

    #[msg("Only the arbiter can perform this action")]
    NotArbiter,

    #[msg("Only the creator or majority holder can perform this action")]
    NotCreatorOrMajorityHolder,

    #[msg("Cannot approve own proposal - requires other party approval")]
    CannotApproveOwnProposal,

    #[msg("Cannot reject own proposal - only the other party can reject")]
    CannotRejectOwnProposal,

    #[msg("Signer is not the withdrawal request owner")]
    NotRequestOwner,

    #[msg("Signer is not the contributor")]
    NotContributor,

    #[msg("Signer wallet does not match contributor record")]
    ContributorWalletMismatch,

    // ========================================================================
    // BUSINESS LOGIC ERRORS (6300-6399)
    // ========================================================================

    #[msg("Withdrawal amount exceeds contributor balance")]
    InsufficientContributorBalance,

    #[msg("Withdrawal request is not in Pending status")]
    RequestNotPending,

    #[msg("Launch parameters have not been approved")]
    LaunchParamsNotApproved,

    #[msg("Launch parameters already approved")]
    LaunchParamsAlreadyApproved,

    #[msg("No launch parameters proposal pending")]
    NoLaunchParamsProposal,

    #[msg("Target marketcap must be greater than zero")]
    ZeroTargetMarketcap,

    #[msg("Unlock percentage per day must be greater than zero")]
    ZeroUnlockPercentagePerDay,

    #[msg("Unlock percentage per day cannot exceed 100% (10000 bps)")]
    UnlockPercentagePerDayTooHigh,

    #[msg("Deadline days must be greater than zero")]
    ZeroDeadlineDays,

    #[msg("Deadline days exceeds maximum allowed")]
    DeadlineDaysTooLong,

    #[msg("Insufficient funds in vault for this operation")]
    InsufficientVaultBalance,

    #[msg("Withdrawal request already exists with this ID")]
    DuplicateWithdrawalRequest,

    #[msg("Cannot refund - no contributors remaining")]
    NoContributorsToRefund,

    #[msg("Cannot launch - no contributors in fund")]
    NoContributors,

    // ========================================================================
    // CPI / SECURITY ERRORS (6400-6499)
    // ========================================================================

    #[msg("Market maker program ID does not match expected program")]
    InvalidMarketMakerProgram,

    #[msg("Launch functionality is not yet implemented - CPI to Market-Maker pending")]
    LaunchNotYetImplemented,

    #[msg("Invalid majority holder candidate provided")]
    InvalidMajorityHolderCandidate,

    #[msg("Contributor does not belong to this fund")]
    ContributorFundMismatch,

    #[msg("Withdrawal request does not belong to this fund")]
    WithdrawalFundMismatch,

    #[msg("Invalid vault account - PDA mismatch")]
    InvalidVault,

    #[msg("Invalid contributor account - PDA mismatch")]
    InvalidContributor,

    // ========================================================================
    // ARITHMETIC ERRORS (6500-6599)
    // ========================================================================

    #[msg("Arithmetic overflow")]
    Overflow,

    #[msg("Arithmetic underflow")]
    Underflow,

    #[msg("Division by zero")]
    DivisionByZero,
}

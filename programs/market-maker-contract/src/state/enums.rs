// ============================================================================
// MARKET MAKER ENUMS
// ============================================================================
// Option C Architecture - External Token Creation on pump.fun
// ============================================================================

use anchor_lang::prelude::*;

/// Status of the Market Maker instance
///
/// Lifecycle Flow:
/// ```
/// Pending -> TokenRegistered -> Active -> Completed
///                   |             |
///                   v             v
///                Paused <------Paused
/// ```
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MarketMakerStatus {
    /// Initial state after receiving launch from Launch Fund.
    /// Awaiting authority to create token on pump.fun and register it.
    /// SOL is held in vault, contributor data is stored.
    #[default]
    Pending,

    /// Token mint has been registered (created externally on pump.fun).
    /// Authority has deposited tokens for distribution.
    /// Contributor allocations can now be initialized.
    TokenRegistered,

    /// All contributor allocations initialized.
    /// Contributors can claim unlocked tokens based on schedule.
    Active,

    /// Paused by arbiter for investigation.
    /// All claims frozen. Can be unpaused to resume.
    Paused,

    /// Terminal state: All tokens have been distributed.
    /// All contributors have fully claimed their allocations.
    Completed,
}

/// Status of a contributor's allocation
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AllocationStatus {
    /// Allocation is active, contributor can claim unlocked tokens
    #[default]
    Active,

    /// All tokens have been claimed
    FullyClaimed,
}

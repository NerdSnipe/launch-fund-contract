// ============================================================================
// LAUNCH FUND PROGRAM
// ============================================================================
// A Solana smart contract for community-driven token launches with contributor
// protection mechanisms.
//
// Key Features:
// - Creator initiates fund with initial deposit
// - Contributors deposit SOL to participate
// - Majority holder (largest contributor) has approval powers
// - Arbiter provides dispute resolution
// - Marketcap-based token unlock schedules
// - Withdrawal requests require approval
// - Refund mechanism protects contributors
//
// See launch-fund-contract.md for full specification.
// ============================================================================

use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;
pub mod utils;

use instructions::*;
use state::UnlockSchedule;

declare_id!("HV2Z2EnfACNbQtDLrFxDdxRPN4cNtrhbyYaLuSxcFPAx");

// ============================================================================
// SECURITY.TXT
// ============================================================================
// Embedded security contact information for vulnerability disclosure.
// See: https://github.com/neodyme-labs/solana-security-txt
// ============================================================================

#[cfg(not(feature = "no-entrypoint"))]
use solana_security_txt::security_txt;

#[cfg(not(feature = "no-entrypoint"))]
security_txt! {
    name: "Launch Fund Contract",
    project_url: "https://token-pumper.fun",
    contacts: "email:sysadmin@token-pumper.fun",
    policy: "https://token-pumper.fun/security-policy",
    preferred_languages: "en",
    source_code: "https://github.com/token-pumper/launch-fund-contract"
}

#[program]
pub mod launch_fund_contract {
    use super::*;

    // ========================================================================
    // FUND INITIALIZATION
    // ========================================================================

    /// Initialize a new Launch Fund with an initial deposit.
    /// The creator becomes the initial majority holder.
    ///
    /// Status: -> Open
    pub fn initialize_fund(
        ctx: Context<InitializeFund>,
        project_name: String,
        description: String,
        platform_url: String,
        withdrawal_fee_bps: u16,
        initial_deposit: u64,
    ) -> Result<()> {
        instructions::initialize::handler(
            ctx,
            project_name,
            description,
            platform_url,
            withdrawal_fee_bps,
            initial_deposit,
        )
    }

    // ========================================================================
    // DEPOSITS
    // ========================================================================

    /// Deposit SOL into an existing Launch Fund.
    /// Creates contributor record if first deposit.
    /// Updates majority holder if this contributor now has the most.
    ///
    /// Allowed when: Open, Paused
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit::handler(ctx, amount)
    }

    // ========================================================================
    // WITHDRAWAL REQUESTS
    // ========================================================================

    /// Request a withdrawal of contributed funds.
    /// Creates a pending withdrawal request that requires approval.
    ///
    /// Allowed when: Open, Paused
    pub fn request_withdrawal(
        ctx: Context<RequestWithdrawal>,
        amount: u64,
        request_id: u64,
    ) -> Result<()> {
        instructions::withdrawal::request::handler(ctx, amount, request_id)
    }

    /// Cancel a pending withdrawal request.
    /// Only the requester can cancel their own request.
    pub fn cancel_withdrawal_request(ctx: Context<CancelWithdrawalRequest>) -> Result<()> {
        instructions::withdrawal::cancel::handler(ctx)
    }

    /// Approve a pending withdrawal request (majority holder action).
    /// Transfers SOL minus fees to the requester.
    pub fn approve_withdrawal(ctx: Context<ApproveWithdrawal>) -> Result<()> {
        instructions::withdrawal::approve::handler(ctx)
    }

    /// Deny a pending withdrawal request (majority holder action).
    /// Returns the request to pending state.
    pub fn deny_withdrawal(ctx: Context<DenyWithdrawal>) -> Result<()> {
        instructions::withdrawal::deny::handler(ctx)
    }

    // ========================================================================
    // LAUNCH PARAMETERS
    // ========================================================================

    /// Propose launch parameters for the token.
    /// Can be proposed by creator or majority holder.
    ///
    /// Allowed when: Open
    pub fn propose_launch_params(
        ctx: Context<ProposeLaunchParams>,
        token_symbol: String,
        token_name: String,
        unlock_schedule: UnlockSchedule,
        metadata_uri: Option<String>,
    ) -> Result<()> {
        instructions::launch_params::propose::handler(
            ctx,
            token_symbol,
            token_name,
            unlock_schedule,
            metadata_uri,
        )
    }

    /// Approve proposed launch parameters.
    /// Must be approved by the other party (creator approves majority's, majority approves creator's).
    pub fn approve_launch_params(ctx: Context<ApproveLaunchParams>) -> Result<()> {
        instructions::launch_params::approve::handler(ctx)
    }

    /// Reject proposed launch parameters.
    /// Returns to Open state with no approved params.
    pub fn reject_launch_params(ctx: Context<RejectLaunchParams>) -> Result<()> {
        instructions::launch_params::reject::handler(ctx)
    }

    // ========================================================================
    // FINALIZATION
    // ========================================================================

    /// Lock funds and launch to Market-Maker program via CPI.
    /// Only majority holder can execute. Requires approved launch params.
    ///
    /// Status: Open -> Launched
    pub fn lock_and_launch<'info>(
        ctx: Context<'_, '_, 'info, 'info, LockAndLaunch<'info>>,
    ) -> Result<()> {
        instructions::finalize::lock_and_launch::handler(ctx)
    }

    /// Initiate refund process (creator/majority holder action).
    /// Sets fund to RefundPending status.
    ///
    /// Status: Open/Paused -> RefundPending
    pub fn initiate_refund(ctx: Context<InitiateRefund>) -> Result<()> {
        instructions::finalize::initiate_refund::handler(ctx)
    }

    /// Claim refund of contributed funds.
    /// Contributors claim their full contribution back.
    ///
    /// Allowed when: RefundPending
    pub fn claim_refund(ctx: Context<ClaimRefund>) -> Result<()> {
        instructions::finalize::claim_refund::handler(ctx)
    }

    // ========================================================================
    // ARBITER ACTIONS
    // ========================================================================

    /// Pause the fund (arbiter only).
    /// Prevents withdrawals and launches while investigating.
    ///
    /// Status: Open -> Paused
    pub fn arbiter_pause_fund(ctx: Context<ArbiterPauseFund>) -> Result<()> {
        instructions::arbiter::pause::handler(ctx)
    }

    /// Unpause the fund (arbiter only).
    /// Returns fund to Open status.
    ///
    /// Status: Paused -> Open
    pub fn arbiter_unpause_fund(ctx: Context<ArbiterUnpauseFund>) -> Result<()> {
        instructions::arbiter::unpause::handler(ctx)
    }

    /// Approve a withdrawal request (arbiter override).
    /// Arbiter can approve any pending withdrawal.
    /// Charges additional arbiter fee.
    pub fn arbiter_approve_withdrawal(ctx: Context<ArbiterApproveWithdrawal>) -> Result<()> {
        instructions::arbiter::approve_withdrawal::handler(ctx)
    }

    /// Deny a withdrawal request (arbiter override).
    /// Arbiter can deny any pending withdrawal.
    pub fn arbiter_deny_withdrawal(ctx: Context<ArbiterDenyWithdrawal>) -> Result<()> {
        instructions::arbiter::deny_withdrawal::handler(ctx)
    }

    /// Force refund (arbiter only).
    /// Immediately sets fund to RefundPending, allowing all contributors to claim.
    ///
    /// Status: Open/Paused -> RefundPending
    pub fn arbiter_force_refund(ctx: Context<ArbiterForceRefund>) -> Result<()> {
        instructions::arbiter::force_refund::handler(ctx)
    }
}

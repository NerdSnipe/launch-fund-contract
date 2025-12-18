// ============================================================================
// REJECT LAUNCH PARAMS INSTRUCTION
// ============================================================================
// Rejects the proposed launch parameters.
//
// Key Features:
// - Clears the pending proposal
// - Allows proposer to create new proposal
//
// Rejection Logic:
// - If creator != majority holder: rejector must be the OTHER party
// - If creator == majority holder: can reject own proposal (to start fresh)
//
// Security Considerations:
// - Must have pending proposal
// - Rejector must be creator or majority holder
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::LaunchParamsRejected;
use crate::state::LaunchFund;

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct RejectLaunchParams<'info> {
    /// The rejector (must be creator or majority holder)
    pub rejector: Signer<'info>,

    /// The Launch Fund
    #[account(
        mut,
        seeds = [LAUNCH_FUND_SEED, launch_fund.creator.as_ref(), launch_fund.project_name.as_bytes()],
        bump = launch_fund.bump
    )]
    pub launch_fund: Account<'info, LaunchFund>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<RejectLaunchParams>) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;
    let rejector = ctx.accounts.rejector.key();

    // Check there's a pending proposal
    require!(
        launch_fund.has_pending_launch_params(),
        LaunchFundError::NoLaunchParamsProposal
    );

    // Verify rejector is authorized (creator or majority holder)
    require!(
        launch_fund.can_manage_launch_params(&rejector),
        LaunchFundError::NotCreatorOrMajorityHolder
    );

    // Get the proposer
    let proposer = launch_fund.launch_params_proposer
        .ok_or(LaunchFundError::NoLaunchParamsProposal)?;

    // Check rejection authorization
    let creator = launch_fund.creator;
    let majority_holder = launch_fund.current_majority_holder;

    if creator != majority_holder {
        // Different people hold the roles - cannot reject own proposal
        // (only the other party can reject)
        require!(
            rejector != proposer,
            LaunchFundError::CannotRejectOwnProposal
        );
    }
    // If creator == majority holder, same person can reject their own proposal
    // (to start over with new params)

    // ========================================================================
    // GET CURRENT TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // CLEAR PROPOSAL
    // ========================================================================

    let launch_fund = &mut ctx.accounts.launch_fund;

    // Store token symbol for event before clearing
    let token_symbol = launch_fund.proposed_launch_params
        .as_ref()
        .map(|p| p.token_symbol.clone())
        .unwrap_or_default();

    // Clear proposal state
    launch_fund.proposed_launch_params = None;
    launch_fund.launch_params_proposer = None;

    launch_fund.last_activity = timestamp;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(LaunchParamsRejected {
        fund: launch_fund.key(),
        token_symbol,
        rejected_by: rejector,
        timestamp,
    });

    msg!(
        "Launch parameters rejected by {}",
        rejector
    );

    Ok(())
}

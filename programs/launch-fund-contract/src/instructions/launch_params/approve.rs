// ============================================================================
// APPROVE LAUNCH PARAMS INSTRUCTION
// ============================================================================
// Approves the proposed launch parameters.
//
// Dual Approval Logic:
// - If creator != majority holder: approver must be the OTHER party
// - If creator == majority holder: same person can approve (they hold both roles)
//
// After Approval:
// - proposed_launch_params -> approved_launch_params
// - Clear proposed_launch_params and proposer
// - Fund can now be launched
//
// Security Considerations:
// - Must have pending proposal
// - Approver must be creator or majority holder
// - If roles are different, cannot self-approve
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::LaunchParamsApproved;
use crate::state::LaunchFund;

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct ApproveLaunchParams<'info> {
    /// The approver (must be creator or majority holder)
    pub approver: Signer<'info>,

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

pub fn handler(ctx: Context<ApproveLaunchParams>) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;
    let approver = ctx.accounts.approver.key();

    // Check fund status
    require!(
        launch_fund.status.allows_launch(),
        LaunchFundError::FundNotOpen
    );

    // Check there's a pending proposal
    require!(
        launch_fund.has_pending_launch_params(),
        LaunchFundError::NoLaunchParamsProposal
    );

    // Verify approver is authorized (creator or majority holder)
    require!(
        launch_fund.can_manage_launch_params(&approver),
        LaunchFundError::NotCreatorOrMajorityHolder
    );

    // Get the proposer
    let proposer = launch_fund.launch_params_proposer
        .ok_or(LaunchFundError::NoLaunchParamsProposal)?;

    // Check dual approval requirement
    let creator = launch_fund.creator;
    let majority_holder = launch_fund.current_majority_holder;

    if creator != majority_holder {
        // Different people hold the roles - cannot self-approve
        require!(
            approver != proposer,
            LaunchFundError::CannotApproveOwnProposal
        );
    }
    // If creator == majority holder, same person can approve their own proposal

    // ========================================================================
    // GET CURRENT TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // MOVE PROPOSAL TO APPROVED
    // ========================================================================

    let launch_fund = &mut ctx.accounts.launch_fund;

    // Clone the proposed params before moving
    let params = launch_fund.proposed_launch_params.clone()
        .ok_or(LaunchFundError::NoLaunchParamsProposal)?;

    let token_symbol = params.token_symbol.clone();
    let token_name = params.token_name.clone();

    // Move to approved
    launch_fund.approved_launch_params = Some(params);

    // Clear proposal state
    launch_fund.proposed_launch_params = None;
    launch_fund.launch_params_proposer = None;

    launch_fund.last_activity = timestamp;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(LaunchParamsApproved {
        fund: launch_fund.key(),
        token_symbol,
        token_name,
        proposed_by: proposer,
        approved_by: approver,
        timestamp,
    });

    msg!(
        "Launch parameters approved by {}",
        approver
    );

    Ok(())
}

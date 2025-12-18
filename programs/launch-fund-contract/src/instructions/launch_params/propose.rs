// ============================================================================
// PROPOSE LAUNCH PARAMS INSTRUCTION
// ============================================================================
// Allows the creator or majority holder to propose launch parameters.
//
// Key Features:
// - Either creator or majority holder can propose
// - Validates token symbol, name, metadata URI, and unlock schedule
// - Stores proposal and proposer for approval workflow
//
// Dual Approval Logic:
// - If creator != majority holder: other party must approve
// - If creator == majority holder: same person can approve own proposal
//
// Security Considerations:
// - Fund must be in Open status
// - No existing approved params (can only propose once until approved/rejected)
// - Marketcap-based unlock schedule with valid parameters
// ============================================================================

use anchor_lang::prelude::*;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::LaunchParamsProposed;
use crate::state::{LaunchFund, LaunchParams, UnlockSchedule};
use crate::utils::validation::*;

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct ProposeLaunchParams<'info> {
    /// The proposer (must be creator or majority holder)
    pub proposer: Signer<'info>,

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

pub fn handler(
    ctx: Context<ProposeLaunchParams>,
    token_symbol: String,
    token_name: String,
    unlock_schedule: UnlockSchedule,
    metadata_uri: Option<String>,
) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;
    let proposer = ctx.accounts.proposer.key();

    // Check fund status
    require!(
        launch_fund.status.allows_launch(),
        LaunchFundError::FundNotOpen
    );

    // Verify proposer is authorized (creator or majority holder)
    require!(
        launch_fund.can_manage_launch_params(&proposer),
        LaunchFundError::NotCreatorOrMajorityHolder
    );

    // Check no approved params exist yet
    require!(
        !launch_fund.has_approved_launch_params(),
        LaunchFundError::LaunchParamsAlreadyApproved
    );

    // Validate launch parameters
    validate_token_symbol(&token_symbol)?;
    validate_token_name(&token_name)?;
    validate_metadata_uri(&metadata_uri)?;
    validate_unlock_schedule(&unlock_schedule)?;

    // ========================================================================
    // GET CURRENT TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // STORE PROPOSAL
    // ========================================================================

    let launch_fund = &mut ctx.accounts.launch_fund;

    let params = LaunchParams {
        token_symbol: token_symbol.clone(),
        token_name: token_name.clone(),
        unlock_schedule: unlock_schedule.clone(),
        metadata_uri: metadata_uri.clone(),
    };

    launch_fund.proposed_launch_params = Some(params);
    launch_fund.launch_params_proposer = Some(proposer);
    launch_fund.last_activity = timestamp;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(LaunchParamsProposed {
        fund: launch_fund.key(),
        token_symbol,
        token_name,
        target_marketcap_usd: unlock_schedule.target_marketcap_usd,
        unlock_percentage_per_day_bps: unlock_schedule.unlock_percentage_per_day_bps,
        deadline_days: unlock_schedule.deadline_days,
        proposed_by: proposer,
        timestamp,
    });

    msg!(
        "Launch parameters proposed by {} (target MC: ${}, {}% per day, {} day deadline)",
        proposer,
        unlock_schedule.target_marketcap_usd,
        unlock_schedule.unlock_percentage_per_day_bps as f64 / 100.0,
        unlock_schedule.deadline_days
    );

    Ok(())
}

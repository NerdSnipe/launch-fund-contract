// ============================================================================
// LOCK AND LAUNCH INSTRUCTION
// ============================================================================
// Transfers all funds to the Market-Maker program via CPI and locks the fund.
//
// Key Features:
// - Verifies Market-Maker program ID matches hard-coded constant
// - Transfers all vault funds to Market-Maker vault
// - Calls Market-Maker's receive_launch via CPI
// - Sends contributor info for token distribution
// - Sets fund status to Locked (terminal)
//
// CPI Security Model:
// - Destination is verified by code, not by humans
// - MARKET_MAKER_PROGRAM_ID is hard-coded into the contract
// - Funds can ONLY go to the verified Market-Maker program
// - Even Arbiter cannot redirect funds elsewhere
//
// Security Considerations:
// - Only majority holder can launch
// - Fund must be in Open status
// - Launch parameters must be approved
// - Market-Maker program ID is verified against constant
// ============================================================================

use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_lang::Discriminator;
use crate::constants::*;
use crate::errors::LaunchFundError;
use crate::events::FundLaunched;
use crate::state::{LaunchFund, Contributor, FundStatus, ContributorInfo};

// ============================================================================
// MARKET MAKER PDA SEEDS (must match market-maker-contract)
// ============================================================================
const MM_MARKET_MAKER_SEED: &[u8] = b"market_maker";
const MM_VAULT_SEED: &[u8] = b"vault";

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct LockAndLaunch<'info> {
    /// The majority holder executing the launch
    #[account(mut)]
    pub launcher: Signer<'info>,

    /// The Launch Fund
    #[account(
        mut,
        seeds = [LAUNCH_FUND_SEED, launch_fund.creator.as_ref(), launch_fund.project_name.as_bytes()],
        bump = launch_fund.bump,
        constraint = launch_fund.current_majority_holder == launcher.key() @ LaunchFundError::NotMajorityHolder
    )]
    pub launch_fund: Account<'info, LaunchFund>,

    /// The vault holding the funds
    /// CHECK: Vault PDA verified by seeds
    #[account(
        mut,
        seeds = [VAULT_SEED, launch_fund.key().as_ref()],
        bump = launch_fund.vault_bump
    )]
    pub vault: SystemAccount<'info>,

    // ========================================================================
    // MARKET-MAKER CPI ACCOUNTS
    // ========================================================================

    /// The Market-Maker program
    /// CHECK: Verified against MARKET_MAKER_PROGRAM_ID constant
    #[account(
        constraint = market_maker_program.key() == MARKET_MAKER_PROGRAM_ID @ LaunchFundError::InvalidMarketMakerProgram
    )]
    pub market_maker_program: UncheckedAccount<'info>,

    /// The Market-Maker state account (to be initialized by MM program)
    /// CHECK: PDA derived from market_maker program seeds
    #[account(
        mut,
        seeds = [MM_MARKET_MAKER_SEED, launch_fund.key().as_ref()],
        seeds::program = MARKET_MAKER_PROGRAM_ID,
        bump
    )]
    pub market_maker_state: UncheckedAccount<'info>,

    /// The Market-Maker vault (receives SOL)
    /// CHECK: PDA derived from market_maker program seeds
    #[account(
        mut,
        seeds = [MM_VAULT_SEED, market_maker_state.key().as_ref()],
        seeds::program = MARKET_MAKER_PROGRAM_ID,
        bump
    )]
    pub market_maker_vault: UncheckedAccount<'info>,

    /// System program
    pub system_program: Program<'info, System>,

    // Remaining accounts: All contributor accounts
    // These are used to build the contributor list for the Market-Maker
}

// ============================================================================
// CPI DATA STRUCTURES (must match market-maker-contract)
// ============================================================================

/// Unlock schedule for Market Maker (matches market-maker-contract)
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
struct MmUnlockSchedule {
    pub target_marketcap_usd: u64,
    pub unlock_percentage_per_day_bps: u16,
    pub deadline_days: u16,
}

/// Contributor info for Market Maker (matches market-maker-contract)
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
struct MmContributorInfo {
    pub wallet: Pubkey,
    pub amount: u64,
    pub percentage_bps: u16,
}

/// Params for receive_launch CPI (matches market-maker-contract)
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
struct MmReceiveLaunchParams {
    pub token_symbol: String,
    pub token_name: String,
    pub unlock_schedule: MmUnlockSchedule,
    pub metadata_uri: Option<String>,
    pub total_amount: u64,
    pub arbiter: Pubkey,
    pub contributor_count: u32,
    pub contributors: Vec<MmContributorInfo>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler<'info>(ctx: Context<'_, '_, 'info, 'info, LockAndLaunch<'info>>) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    let launch_fund = &ctx.accounts.launch_fund;

    // Check fund status
    require!(
        launch_fund.status == FundStatus::Open,
        LaunchFundError::FundNotOpen
    );

    // Check launch parameters are approved
    require!(
        launch_fund.has_approved_launch_params(),
        LaunchFundError::LaunchParamsNotApproved
    );

    // ========================================================================
    // BUILD CONTRIBUTOR LIST FROM REMAINING ACCOUNTS
    // ========================================================================

    let total_funds = launch_fund.total_funds;
    let fund_key = launch_fund.key();
    let mut contributors: Vec<ContributorInfo> = Vec::new();

    for account_info in ctx.remaining_accounts.iter() {
        // Try to deserialize as Contributor
        let contributor_data = account_info.try_borrow_data()?;

        // Skip if too small to be a Contributor account
        if contributor_data.len() < 8 + Contributor::SPACE - 8 {
            continue;
        }

        // Check discriminator matches Contributor
        let discriminator = &contributor_data[..8];

        if discriminator != Contributor::DISCRIMINATOR {
            continue;
        }

        // Deserialize the contributor
        let contributor: Contributor = Contributor::try_deserialize(
            &mut &contributor_data[..]
        )?;

        // Verify contributor belongs to this fund
        require!(
            contributor.fund == fund_key,
            LaunchFundError::ContributorFundMismatch
        );

        // Skip contributors with zero balance
        if contributor.amount == 0 {
            continue;
        }

        // Calculate percentage
        let percentage_bps = contributor.calculate_percentage_bps(total_funds);

        contributors.push(ContributorInfo {
            wallet: contributor.wallet,
            amount: contributor.amount,
            percentage_bps,
        });
    }

    // Ensure we have contributors
    require!(
        !contributors.is_empty(),
        LaunchFundError::NoContributors
    );

    // ========================================================================
    // GET LAUNCH PARAMS
    // ========================================================================

    let launch_params = launch_fund.approved_launch_params.clone()
        .ok_or(LaunchFundError::LaunchParamsNotApproved)?;

    let token_symbol = launch_params.token_symbol.clone();
    let token_name = launch_params.token_name.clone();

    // ========================================================================
    // GET CURRENT TIMESTAMP
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    // ========================================================================
    // TRANSFER SOL TO MARKET-MAKER VAULT
    // ========================================================================

    // Prepare vault signer seeds
    let fund_key = ctx.accounts.launch_fund.key();
    let vault_bump = ctx.accounts.launch_fund.vault_bump;
    let vault_seeds = &[VAULT_SEED, fund_key.as_ref(), &[vault_bump]];
    let vault_signer = &[&vault_seeds[..]];

    // Transfer all funds to Market-Maker vault
    if total_funds > 0 {
        system_program::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.market_maker_vault.to_account_info(),
                },
                vault_signer,
            ),
            total_funds,
        )?;

        msg!("Transferred {} lamports to Market-Maker vault", total_funds);
    }

    // ========================================================================
    // CPI TO MARKET-MAKER receive_launch
    // ========================================================================

    // Build the CPI params
    let mm_params = MmReceiveLaunchParams {
        token_symbol: token_symbol.clone(),
        token_name: token_name.clone(),
        unlock_schedule: MmUnlockSchedule {
            target_marketcap_usd: launch_params.unlock_schedule.target_marketcap_usd,
            unlock_percentage_per_day_bps: launch_params.unlock_schedule.unlock_percentage_per_day_bps,
            deadline_days: launch_params.unlock_schedule.deadline_days,
        },
        metadata_uri: launch_params.metadata_uri.clone(),
        total_amount: total_funds,
        arbiter: launch_fund.arbiter,
        contributor_count: contributors.len() as u32,
        contributors: contributors.iter().map(|c| MmContributorInfo {
            wallet: c.wallet,
            amount: c.amount,
            percentage_bps: c.percentage_bps,
        }).collect(),
    };

    // Build the instruction discriminator for receive_launch
    // Anchor uses the first 8 bytes of SHA256("global:receive_launch")
    // Pre-computed: sha256("global:receive_launch")[0..8]
    let receive_launch_discriminator: [u8; 8] = [220, 171, 35, 108, 182, 60, 108, 229];

    // Serialize the instruction data
    let mut instruction_data = Vec::new();
    instruction_data.extend_from_slice(&receive_launch_discriminator);
    mm_params.serialize(&mut instruction_data)?;

    // Build the account metas for the CPI
    let account_metas = vec![
        AccountMeta::new(ctx.accounts.launcher.key(), true),           // launcher (signer)
        AccountMeta::new_readonly(ctx.accounts.launch_fund.key(), false), // launch_fund
        AccountMeta::new(ctx.accounts.market_maker_state.key(), false),   // market_maker (init)
        AccountMeta::new(ctx.accounts.market_maker_vault.key(), false),   // vault
        AccountMeta::new_readonly(ctx.accounts.system_program.key(), false), // system_program
    ];

    // Build the instruction
    let cpi_instruction = anchor_lang::solana_program::instruction::Instruction {
        program_id: MARKET_MAKER_PROGRAM_ID,
        accounts: account_metas,
        data: instruction_data,
    };

    // Build the account infos for the CPI
    let cpi_account_infos = vec![
        ctx.accounts.launcher.to_account_info(),
        ctx.accounts.launch_fund.to_account_info(),
        ctx.accounts.market_maker_state.to_account_info(),
        ctx.accounts.market_maker_vault.to_account_info(),
        ctx.accounts.system_program.to_account_info(),
    ];

    // Make the CPI call
    anchor_lang::solana_program::program::invoke(
        &cpi_instruction,
        &cpi_account_infos,
    )?;

    msg!("CPI to Market-Maker receive_launch completed successfully");

    // ========================================================================
    // UPDATE FUND STATE
    // ========================================================================

    let launch_fund = &mut ctx.accounts.launch_fund;
    let amount_transferred = launch_fund.total_funds;
    let contributor_count = launch_fund.contributor_count;

    // Set to Locked status
    launch_fund.status = FundStatus::Locked;
    launch_fund.total_funds = 0;
    launch_fund.last_activity = timestamp;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(FundLaunched {
        fund: launch_fund.key(),
        token_symbol,
        token_name,
        amount_transferred,
        launched_by: ctx.accounts.launcher.key(),
        contributor_count,
        market_maker_program: MARKET_MAKER_PROGRAM_ID,
        timestamp,
    });

    msg!(
        "Fund launched! {} lamports transferred to Market-Maker",
        amount_transferred
    );

    Ok(())
}

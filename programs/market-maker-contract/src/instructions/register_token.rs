// ============================================================================
// REGISTER TOKEN INSTRUCTION
// ============================================================================
// Called by the authority after creating the token on pump.fun.
// This registers the external token mint and deposits tokens for distribution.
//
// Flow:
// 1. Authority creates token on pump.fun (off-chain)
// 2. Authority calls this instruction with the token mint
// 3. Authority transfers tokens to the distribution vault
// 4. Status changes from Pending -> TokenRegistered
//
// Security:
// - Only the authority (inherited from Launch Fund) can register
// - Token can only be registered once
// - Must be in Pending status
// ============================================================================

use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount, Mint, Transfer, transfer};
use crate::constants::*;
use crate::errors::MarketMakerError;
use crate::events::TokenRegistered;
use crate::state::{MarketMaker, MarketMakerStatus};

// ============================================================================
// ACCOUNTS
// ============================================================================

#[derive(Accounts)]
pub struct RegisterToken<'info> {
    /// The authority registering the token (must match market_maker.authority)
    #[account(mut)]
    pub authority: Signer<'info>,

    /// The Market Maker state account
    #[account(
        mut,
        seeds = [MARKET_MAKER_SEED, market_maker.launch_fund.as_ref()],
        bump = market_maker.bump,
        constraint = market_maker.is_authority(&authority.key()) @ MarketMakerError::NotAuthority,
        constraint = market_maker.status == MarketMakerStatus::Pending @ MarketMakerError::InvalidStatus,
        constraint = !market_maker.has_token_registered() @ MarketMakerError::TokenAlreadyRegistered
    )]
    pub market_maker: Account<'info, MarketMaker>,

    /// The token mint (created on pump.fun)
    pub token_mint: Account<'info, Mint>,

    /// Authority's token account (source of tokens)
    #[account(
        mut,
        constraint = authority_token_account.owner == authority.key(),
        constraint = authority_token_account.mint == token_mint.key()
    )]
    pub authority_token_account: Account<'info, TokenAccount>,

    /// Distribution vault token account (destination for tokens)
    /// This is a PDA-owned token account that holds tokens for distribution
    #[account(
        init,
        payer = authority,
        seeds = [DISTRIBUTION_VAULT_SEED, market_maker.key().as_ref()],
        bump,
        token::mint = token_mint,
        token::authority = market_maker
    )]
    pub distribution_vault: Account<'info, TokenAccount>,

    /// Token program
    pub token_program: Program<'info, Token>,

    /// System program
    pub system_program: Program<'info, System>,
}

// ============================================================================
// HANDLER
// ============================================================================

pub fn handler(ctx: Context<RegisterToken>, tokens_for_distribution: u64) -> Result<()> {
    // ========================================================================
    // VALIDATION
    // ========================================================================

    require!(
        tokens_for_distribution > 0,
        MarketMakerError::ZeroTokenAmount
    );

    // Ensure authority has enough tokens
    require!(
        ctx.accounts.authority_token_account.amount >= tokens_for_distribution,
        MarketMakerError::InsufficientTokenBalance
    );

    // ========================================================================
    // TRANSFER TOKENS TO DISTRIBUTION VAULT
    // ========================================================================

    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.authority_token_account.to_account_info(),
            to: ctx.accounts.distribution_vault.to_account_info(),
            authority: ctx.accounts.authority.to_account_info(),
        },
    );

    transfer(transfer_ctx, tokens_for_distribution)?;

    // ========================================================================
    // UPDATE MARKET MAKER STATE
    // ========================================================================

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    let market_maker = &mut ctx.accounts.market_maker;

    market_maker.token_mint = Some(ctx.accounts.token_mint.key());
    market_maker.total_tokens_for_distribution = tokens_for_distribution;
    market_maker.status = MarketMakerStatus::TokenRegistered;
    market_maker.token_registered_at = timestamp;
    market_maker.last_activity = timestamp;

    // ========================================================================
    // EMIT EVENT
    // ========================================================================

    emit!(TokenRegistered {
        market_maker: market_maker.key(),
        token_mint: ctx.accounts.token_mint.key(),
        tokens_for_distribution,
        registered_by: ctx.accounts.authority.key(),
        timestamp,
    });

    msg!(
        "Token registered: {} with {} tokens for distribution",
        ctx.accounts.token_mint.key(),
        tokens_for_distribution
    );

    Ok(())
}

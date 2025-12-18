// ============================================================================
// INSTRUCTIONS MODULE
// ============================================================================
// Option C Architecture - External Token Creation on pump.fun
// Marketcap-Based Unlock System
//
// Instruction Flow:
// 1. receive_launch - CPI from Launch Fund, initializes Market Maker
// 2. initialize_contributor_record - Authority stores contributor data on-chain
// 3. register_token - Authority registers pump.fun token, deposits tokens
// 4. initialize_allocation - Create allocation (verifies against record)
// 5. confirm_marketcap_reached - Authority/arbiter confirms MC target hit
// 6. claim_tokens - Contributors claim unlocked tokens
// ============================================================================

pub mod receive_launch;
pub mod initialize_contributor_record;
pub mod register_token;
pub mod initialize_allocation;
pub mod confirm_marketcap_reached;
pub mod claim_tokens;

pub use receive_launch::*;
pub use initialize_contributor_record::*;
pub use register_token::*;
pub use initialize_allocation::*;
pub use confirm_marketcap_reached::*;
pub use claim_tokens::*;

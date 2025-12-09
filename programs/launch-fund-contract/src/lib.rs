use anchor_lang::prelude::*;

declare_id!("HV2Z2EnfACNbQtDLrFxDdxRPN4cNtrhbyYaLuSxcFPAx");

#[program]
pub mod launch_fund_contract {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

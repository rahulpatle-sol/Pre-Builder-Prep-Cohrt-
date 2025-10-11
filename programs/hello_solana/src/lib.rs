use anchor_lang::prelude::*;

declare_id!("9YkyhnVLwVTABwqLbr8VWW11k1aRoVdBiyUmjBvPpr12");

#[program]
pub mod hello_solana {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

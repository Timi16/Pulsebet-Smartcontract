use anchor_lang::prelude::*;

declare_id!("BJzdArdxRPs4AqXWBoXaaBz43UKPYZYVFQ93tggGPp8j");

#[program]
pub mod pulsebet {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

use anchor_lang::prelude::*;

declare_id!("Emuog4mFRY1et2FgNqE1PDzbbM6vRd6st5kNf5UwvoMa");

#[program]
pub mod pdaescrow {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

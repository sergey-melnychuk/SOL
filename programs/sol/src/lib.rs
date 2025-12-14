use anchor_lang::prelude::*;

declare_id!("99oUys1m5n52NvpNFxW4ENrz9gNabpZUNwUXRVR6krmF");

#[program]
pub mod sol {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

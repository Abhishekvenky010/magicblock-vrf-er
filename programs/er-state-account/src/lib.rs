#![allow(unexpected_cfgs)]
#![allow(deprecated)]

use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::ephemeral;

mod instructions;
mod state;

use instructions::*;

declare_id!("61NCYXP2kgerBS8pHtBFPP8tKppWqkySQbXsp5pDqkEU");

#[ephemeral]
#[program]
pub mod er_state_account {

    use super::*;

    pub fn initialize(ctx: Context<InitUser>) -> Result<()> {
        ctx.accounts.initialize(&ctx.bumps)?;

        Ok(())
    }

    pub fn create_randomness_request(
        ctx: Context<RandomnessRequest>,
        client_seed: u8,
    ) -> Result<()> {
        ctx.accounts.create_request_randomness(client_seed)
    }

    pub fn update(ctx: Context<UpdateUser>, randomness: [u8; 32]) -> Result<()> {
        ctx.accounts.update(randomness)?;

        Ok(())
    }

    pub fn delegate(ctx: Context<Delegate>) -> Result<()> {
        ctx.accounts.delegate()?;

        Ok(())
    }

    pub fn undelegate(ctx: Context<Undelegate>) -> Result<()> {
        ctx.accounts.undelegate()?;

        Ok(())
    }

    pub fn close(ctx: Context<CloseUser>) -> Result<()> {
        ctx.accounts.close()?;

        Ok(())
    }
}

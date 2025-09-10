use anchor_lang::prelude::*;

declare_id!("8fNdkzFz4gfh9VfxEdtXECUdy6UWcjAWLo2NL6kjrXLL");

#[program]
pub mod program_b {
    use super::*;
    pub fn initializecounter (ctx: Context<InitializeCounter>,) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count = 0;
        Ok(())
    }

    pub fn increment (ctx: Context<Increment>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count += 1;
        Ok(())
    }
}


#[derive(Accounts)]

pub struct InitializeCounter<'info> {
    #[account(init,
    payer = user,
    space = 8 + 8)]
    pub counter: Account<'info, Counter>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]

pub struct Increment<'info> {
    #[account(mut)]
    pub counter: Account<'info, Counter>,

}


#[account]

pub struct Counter {
    count: u64,
}
use anchor_lang::prelude::*;

declare_id!("5Aen9GvdPNqqBPdfQiB59k6qZQKk2BxG6Ev8qNHXnnLD");
#[program]

pub mod cpi_caller{
    use super::*;
    pub fn cpi_increment (ctx: Context<CpiIncrement>) -> Result<()> {
        let cpi_program = ctx.accounts.callee_program.to_account_info();
        let cpi_accounts = program_b::cpi::accounts::Increment {
            counter: ctx.accounts.counter.to_account_info(),
        };

        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);

        program_b::cpi::increment(cpi_ctx)?;
        Ok(())
    }
}


#[derive(Accounts)]

pub struct CpiIncrement<'info> {
     #[account(mut)]
     pub counter: Account<'info, program_b::Counter>,
     pub callee_program : Program<'info, program_b::program::ProgramB>,
     pub system_program : Program<'info, System>,
}
use anchor_lang::prelude::*;

// This is your program's public key and it will update
// automatically when you build the project.
declare_id!("5ZMvDVc3NQABdVkeCEBBLvJtkd6ubfND6PEFukX8vajV");

#[program]
pub mod staking_contract {
    use super::*;

    pub fn init(ctx: Context<Initialize>) -> Result<()> {
        let stake_acc = &mut ctx.accounts.stake_account;
        stake_acc.owner = *ctx.accounts.user.key;
        stake_acc.reward_point = 0;
        stake_acc.last_staked = 0;
        stake_acc.staked_amount = 0;
        Ok(())
    }

    pub fn stake(ctx: Context<Stake>, amount: u64) -> Result<()> {
        let stake_acc = &mut *ctx.accounts.stake_account;

        require!(
            stake_acc.owner == ctx.accounts.user.key(),
            CustomError::Unauthorized
        );
        stake_acc.last_staked = Clock::get()?.unix_timestamp;
        stake_acc.staked_amount += amount;
        Ok(())
    }

    pub fn Unstake(ctx: Context<Unstake>, amount: u64) -> Result<()> {
        let stake_acc = &mut *ctx.accounts.stake_account;

        require!(
            stake_acc.owner == ctx.accounts.user.key(),
            CustomError::Unauthorized
        );
        require!(stake_acc.staked_amount >= amount, CustomError::Insufficient);

        stake_acc.staked_amount -= amount;
        Ok(())
    }

    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        let stake_acc = &mut *ctx.accounts.stake_account;

        require!(
            stake_acc.owner == ctx.accounts.user.key(),
            CustomError::Unauthorized
        );

        let now = Clock::get()?.unix_timestamp;
        let mut staking_period = now - (stake_acc.last_staked as i64);
        let reward = (staking_period as u64) * stake_acc.staked_amount;
        stake_acc.reward_point += reward;
        stake_acc.last_staked = now;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init,payer = user, space = 8 + 32 + 8 + 8 + 8)]
    pub stake_account: Account<'info, StakeData>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut)]
    pub stake_account: Account<'info, StakeData>,
}

#[derive(Accounts)]
pub struct Unstake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut)]
    pub stake_account: Account<'info, StakeData>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut)]
    pub stake_account: Account<'info, StakeData>,
}

#[account]
pub struct StakeData {
    pub owner: Pubkey,
    pub last_staked: i64,
    pub staked_amount: u64,
    pub reward_point: u64,
}

#[error_code]
pub enum CustomError {
    #[msg("Unauthorized: You must be the owner.")]
    Unauthorized,

    #[msg("Insufficient amount")]
    Insufficient,
}

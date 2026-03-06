use anchor_lang::prelude::*;

declare_id!("HxYmvprM6E848b1Zjx7GpVpLPuQHu5t7KAuRGG4Gky47");

#[program]
pub mod qhatuy_wallet {
    use super::*;

    // CREATE WALLET
    pub fn create_wallet(
        ctx: Context<CreateWallet>,
        wallet_id: u64,
        name: String,
        balance: u64,
    ) -> Result<()> {

        require!(name.len() <= 50, WalletError::NameTooLong);

        let wallet = &mut ctx.accounts.wallet;

        wallet.owner = ctx.accounts.user.key();
        wallet.wallet_id = wallet_id;
        wallet.name = name;
        wallet.balance = balance;

        Ok(())
    }

    // READ WALLET
    pub fn get_wallet(ctx: Context<GetWallet>) -> Result<()> {

        let wallet = &ctx.accounts.wallet;

        msg!("Owner: {}", wallet.owner);
        msg!("Wallet ID: {}", wallet.wallet_id);
        msg!("Name: {}", wallet.name);
        msg!("Balance: {}", wallet.balance);

        Ok(())
    }

    // UPDATE WALLET
    pub fn update_wallet(
        ctx: Context<UpdateWallet>,
        new_name: String,
        new_balance: u64,
    ) -> Result<()> {

        require!(new_name.len() <= 50, WalletError::NameTooLong);

        let wallet = &mut ctx.accounts.wallet;

        wallet.name = new_name;
        wallet.balance = new_balance;

        Ok(())
    }

    // DELETE WALLET
    pub fn delete_wallet(_ctx: Context<DeleteWallet>) -> Result<()> {
        Ok(())
    }
}

#[account]
pub struct Wallet {
    pub owner: Pubkey,
    pub wallet_id: u64,
    pub name: String,
    pub balance: u64,
}

impl Wallet {
    pub const SIZE: usize = 32 + 8 + 4 + 50 + 8;
}

#[derive(Accounts)]
#[instruction(wallet_id: u64)]
pub struct CreateWallet<'info> {

    #[account(
        init,
        payer = user,
        space = 8 + Wallet::SIZE,
        seeds = [
            b"wallet",
            user.key().as_ref(),
            &wallet_id.to_le_bytes()
        ],
        bump
    )]
    pub wallet: Account<'info, Wallet>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct GetWallet<'info> {

    pub wallet: Account<'info, Wallet>,
}

#[derive(Accounts)]
pub struct UpdateWallet<'info> {

    #[account(mut)]
    pub wallet: Account<'info, Wallet>,

    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct DeleteWallet<'info> {

    #[account(
        mut,
        close = owner
    )]
    pub wallet: Account<'info, Wallet>,

    pub owner: Signer<'info>,
}

#[error_code]
pub enum WalletError {
    #[msg("Wallet name too long")]
    NameTooLong,
}
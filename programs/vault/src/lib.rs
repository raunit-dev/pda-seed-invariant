use anchor_lang::prelude::*;

declare_id!("ERD8EqTCKcsKEx4bLGdpkJN4q6sTkxZfACVeLYoZZryi");

#[program]
pub mod profile_system {
    use super::*;

    pub fn initialize_profile(ctx: Context<InitializeProfile>) -> Result<()> {
        let profile = &mut ctx.accounts.profile;
        profile.authority = ctx.accounts.user.key();
        profile.bump = ctx.bumps.profile;
        Ok(())
    }

    pub fn admin_create_profile(ctx: Context<AdminCreate>, user_key: Pubkey) -> Result<()> {
        // Runtime seed verification once during init path.
        let (expected_pda, bump) =
            Pubkey::find_program_address(&[b"profile", user_key.as_ref()], ctx.program_id);
        require_keys_eq!(
            ctx.accounts.profile.key(),
            expected_pda,
            ErrorCode::SeedMismatch
        );

        let profile = &mut ctx.accounts.profile;
        profile.authority = user_key;
        profile.bump = bump;
        Ok(())
    }

    pub fn update_bio(ctx: Context<UpdateBio>, new_bio: String) -> Result<()> {
        require!(new_bio.len() <= 200, ErrorCode::BioTooLong);
        ctx.accounts.profile.bio = new_bio;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeProfile<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init,
        payer = user,
        space = 8 + 32 + 4 + 200 + 1,
        seeds = [b"profile", user.key().as_ref()],
        bump
    )]
    pub profile: Account<'info, UserProfile>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(user_key: Pubkey)]
pub struct AdminCreate<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    /// CHECK: We manually verify this is the correct PDA in the handler.
    #[account(
        init,
        payer = admin,
        space = 8 + 32 + 4 + 200 + 1,
    )]
    pub profile: Account<'info, UserProfile>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateBio<'info> {
    pub authority: Signer<'info>,
    #[account(
        mut,
        constraint = profile.authority == authority.key() @ ErrorCode::Unauthorized
    )]
    pub profile: Account<'info, UserProfile>,
}

#[account]
pub struct UserProfile {
    pub authority: Pubkey,
    pub bio: String,
    pub bump: u8,
}

#[error_code]
pub enum ErrorCode {
    #[msg("The provided account does not match the required PDA seeds.")]
    SeedMismatch,
    #[msg("Only the profile authority can update this profile.")]
    Unauthorized,
    #[msg("Bio length exceeds 200 bytes.")]
    BioTooLong,
}

// pub mod constants;
// pub mod error;
// pub mod instructions;
// pub mod state;

// use anchor_lang::prelude::*;

// pub use constants::*;
// pub use instructions::*;
// pub use state::*;

// declare_id!("DFT8JMHf3qkQw8yWqw3q9T9dTkJRAZVtAz8DZchUxJ2u");

// #[program]
// pub mod certachain {
//     use super::*;

//     pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
//         initialize::handler(ctx)
//     }
// }

use anchor_lang::prelude::*;

declare_id!("DFT8JMHf3qkQw8yWqw3q9T9dTkJRAZVtAz8DZchUxJ2u");

#[program]
pub mod certachain {
    use super::*;

    pub fn issue_certificate(
        ctx: Context<IssueCertificate>,
        student: Pubkey,
        course: String,
        institution: String,
        issue_date: String,
    ) -> Result<()> {
        let cert = &mut ctx.accounts.certificate;

        cert.student = student;
        cert.course = course;
        cert.institution = institution;
        cert.issue_date = issue_date;
        cert.issuer = ctx.accounts.issuer.key();
        cert.valid = true;

        Ok(())
    }

    pub fn verify_certificate(_ctx: Context<VerifyCertificate>) -> Result<()> {
        Ok(())
    }

    pub fn revoke_certificate(ctx: Context<RevokeCertificate>) -> Result<()> {
        let cert = &mut ctx.accounts.certificate;

        require!(
            cert.issuer == ctx.accounts.issuer.key(),
            ErrorCode::Unauthorized
        );

        cert.valid = false;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct IssueCertificate<'info> {
    #[account(init, payer = issuer, space = 8 + Certificate::MAX_SIZE)]
    pub certificate: Account<'info, Certificate>,

    #[account(mut)]
    pub issuer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct VerifyCertificate<'info> {
    pub certificate: Account<'info, Certificate>,
}

#[derive(Accounts)]
pub struct RevokeCertificate<'info> {
    #[account(mut)]
    pub certificate: Account<'info, Certificate>,

    pub issuer: Signer<'info>,
}

#[account]
pub struct Certificate {
    pub student: Pubkey,
    pub issuer: Pubkey,
    pub course: String,
    pub institution: String,
    pub issue_date: String,
    pub valid: bool,
}

impl Certificate {
    const MAX_SIZE: usize =
        32 +
        32 +
        4 + 100 +
        4 + 100 +
        4 + 50 +
        1;
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized action")]
    Unauthorized,
}

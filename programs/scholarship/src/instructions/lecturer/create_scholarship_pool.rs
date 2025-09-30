use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::constants::*;
use crate::error::ScholarshipError;
use crate::instructions::shared::transfer_tokens;
use crate::state::*;

#[derive(Accounts)]
#[instruction(
    seed: u64,
    amount: u64,
    scholarship_purpose: String,
    max_request_amount: u64
)]
pub struct CreateScholarshipPool<'info> {
    #[account(mut)]
    pub lecturer: Signer<'info>,

    #[account(mint::token_program = token_program)]
    pub mint: Box<InterfaceAccount<'info, Mint>>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = lecturer,
        associated_token::token_program = token_program
    )]
    pub lecturer_token_account: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        init,
        payer = lecturer,
        space = ANCHOR_DISCRIMINATOR + Scholarship::INIT_SPACE,
        seeds = [b"scholarship", lecturer.key().as_ref(), seed.to_le_bytes().as_ref()],
        bump
    )]
    pub scholarship: Box<Account<'info, Scholarship>>,

    #[account(
        init,
        payer = lecturer,
        associated_token::mint = mint,
        associated_token::authority = scholarship,
        associated_token::token_program = token_program
    )]
    pub scholarship_vault: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer = lecturer,
        space = 8 + GlobalScholarshipState::INIT_SPACE,
        seeds = [b"global-scholarship-state"],
        bump
    )]
    pub global_state: Account<'info, GlobalScholarshipState>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

fn initialize_global_state_if_needed(global_state: &mut Account<GlobalScholarshipState>, bump: u8) {
    if global_state.total_scholarships_created == 0
        && global_state.total_scholarships_closed == 0
        && global_state.total_requests_approved == 0
        && global_state.total_requests_rejected == 0
        && global_state.total_volume_disbursed == 0
    {
        global_state.total_scholarships_created = 0;
        global_state.total_scholarships_closed = 0;
        global_state.total_requests_approved = 0;
        global_state.total_requests_rejected = 0;
        global_state.total_volume_disbursed = 0;
        global_state.bump = bump;

        msg!("Global scholarship state initialized");
    }
}

pub fn create_scholarship_pool(
    context: Context<CreateScholarshipPool>,
    seed: u64,
    amount: u64,
    scholarship_purpose: String,
    max_request_amount: u64,
) -> Result<()> {
    require!(amount > 0, ScholarshipError::InvalidAmount);
    require!(
        !scholarship_purpose.is_empty(),
        ScholarshipError::EmptyPurpose
    );
    require!(
        scholarship_purpose.len() <= 100,
        ScholarshipError::PurposeTooLong
    );

    require!(
        max_request_amount > 0,
        ScholarshipError::InvalidMaxRequestAmount
    );
    require!(
        max_request_amount <= amount,
        ScholarshipError::MaxRequestExceedsTotalAmount
    );

    transfer_tokens(
        &context.accounts.lecturer_token_account,
        &context.accounts.scholarship_vault,
        &amount,
        &context.accounts.mint,
        &context.accounts.lecturer,
        &context.accounts.token_program,
    )?;

    initialize_global_state_if_needed(
        &mut context.accounts.global_state,
        context.bumps.global_state,
    );

    context.accounts.scholarship.set_inner(Scholarship {
        seed,
        lecturer: context.accounts.lecturer.key(),
        mint: context.accounts.mint.key(),
        total_amount: amount,
        available_amount: amount,
        scholarship_purpose: scholarship_purpose.clone(),
        scholarship_requests: Vec::new(),
        max_request_amount,
        bump: context.bumps.scholarship,
    });

    let global_state = &mut context.accounts.global_state;
    global_state.total_scholarships_created = global_state
        .total_scholarships_created
        .checked_add(1)
        .ok_or(ScholarshipError::CalculationError)?;

    emit!(crate::ScholarshipPoolCreatedEvent {
        scholarship: context.accounts.scholarship.key(),
        lecturer: context.accounts.lecturer.key(),
        mint: context.accounts.mint.key(),
        amount,
        max_request_amount,
        purpose: scholarship_purpose.clone(),
    });

    msg!(
        "Scholarship pool created by lecturer {} with {} tokens (max request: {}) for purpose: {}",
        context.accounts.lecturer.key(),
        amount,
        max_request_amount,
        scholarship_purpose
    );

    Ok(())
}

#[event]
pub struct ScholarshipPoolCreatedEvent {
    pub scholarship: Pubkey,
    pub lecturer: Pubkey,
    pub mint: Pubkey,
    pub amount: u64,
    pub max_request_amount: u64,
    pub purpose: String,
}

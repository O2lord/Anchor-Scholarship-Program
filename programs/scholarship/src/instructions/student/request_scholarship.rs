use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::error::*;
use crate::state::*;

#[derive(Accounts)]
pub struct RequestScholarship<'info> {
    #[account(mut)]
    pub student: Signer<'info>,

    #[account(mut)]
    pub lecturer: SystemAccount<'info>,

    #[account(
        mut,
        has_one = lecturer,
        has_one = mint,
        seeds = [b"scholarship", scholarship.lecturer.key().as_ref(), scholarship.seed.to_le_bytes().as_ref()],
        bump = scholarship.bump
    )]
    pub scholarship: Account<'info, Scholarship>,

    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        init_if_needed,
        payer = student,
        associated_token::mint = mint,
        associated_token::authority = student,
        associated_token::token_program = token_program,
    )]
    pub student_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = scholarship,
        associated_token::token_program = token_program,
    )]
    pub scholarship_vault: InterfaceAccount<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn request_scholarship(
    ctx: Context<RequestScholarship>,
    amount: u64,
    scholarship_reason: String,
) -> Result<()> {
    let scholarship = &mut ctx.accounts.scholarship;

    require!(amount > 0, ScholarshipError::InvalidAmount);
    require!(
        !scholarship_reason.is_empty(),
        ScholarshipError::EmptyReason
    );
    require!(
        scholarship_reason.len() <= 300,
        ScholarshipError::ReasonTooLong
    );

    require!(
        scholarship.scholarship_requests.len() < 100,
        ScholarshipError::TooManyRequests
    );

    let existing_pending = scholarship
        .scholarship_requests
        .iter()
        .any(|request| request.student == ctx.accounts.student.key() && request.status == 0);

    require!(!existing_pending, ScholarshipError::PendingRequestExists);

    require!(
        amount <= scholarship.max_request_amount,
        ScholarshipError::ExceedsMaxRequestAmount
    );

    require!(
        amount <= scholarship.available_amount,
        ScholarshipError::InsufficientFunds
    );

    scholarship.scholarship_requests.push(ScholarshipRequest {
        student: ctx.accounts.student.key(),
        amount,
        approved_amount: 0,
        timestamp: Clock::get()?.unix_timestamp,
        scholarship_reason: scholarship_reason.clone(),
        status: 0,
        lecturer_response: String::new(),
    });

    emit!(crate::ScholarshipRequestedEvent {
        scholarship: scholarship.key(),
        lecturer: scholarship.lecturer,
        student: ctx.accounts.student.key(),
        amount,
        reason: scholarship_reason.clone(),
        timestamp: Clock::get()?.unix_timestamp,
    });

    msg!(
        "Scholarship request submitted by student {} for {} tokens (max allowed: {}). Reason: {}",
        ctx.accounts.student.key(),
        amount,
        scholarship.max_request_amount,
        scholarship_reason
    );

    Ok(())
}

#[event]
pub struct ScholarshipRequestedEvent {
    pub scholarship: Pubkey,
    pub lecturer: Pubkey,
    pub student: Pubkey,
    pub amount: u64,
    pub reason: String,
    pub timestamp: i64,
}

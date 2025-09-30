use crate::error::*;
use crate::state::*;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct RejectScholarship<'info> {
    #[account(mut)]
    pub lecturer: Signer<'info>,

    #[account(
        mut,
        has_one = lecturer,
        seeds = [b"scholarship", scholarship.lecturer.key().as_ref(), scholarship.seed.to_le_bytes().as_ref()],
        bump = scholarship.bump
    )]
    pub scholarship: Account<'info, Scholarship>,

    #[account(
        mut,
        seeds = [b"global-scholarship-state"],
        bump = global_state.bump
    )]
    pub global_state: Account<'info, GlobalScholarshipState>,
}

pub fn reject_scholarship(
    ctx: Context<RejectScholarship>,
    request_index: u8,
    lecturer_response: String,
) -> Result<()> {
    let scholarship_key = ctx.accounts.scholarship.key();
    let lecturer_key = ctx.accounts.lecturer.key();
    let index = request_index as usize;

    require!(
        !lecturer_response.is_empty(),
        ScholarshipError::EmptyResponse
    );
    require!(
        lecturer_response.len() <= 200,
        ScholarshipError::ResponseTooLong
    );

    require!(
        index < ctx.accounts.scholarship.scholarship_requests.len(),
        ScholarshipError::InvalidRequestIndex
    );

    let student_key = ctx.accounts.scholarship.scholarship_requests[index].student;
    let request_amount = ctx.accounts.scholarship.scholarship_requests[index].amount;
    let request_status = ctx.accounts.scholarship.scholarship_requests[index].status;

    require!(request_status == 0, ScholarshipError::RequestNotPending);

    let scholarship = &mut ctx.accounts.scholarship;
    let request = &mut scholarship.scholarship_requests[index];
    request.status = 2;
    request.lecturer_response = lecturer_response.clone();

    let global_state = &mut ctx.accounts.global_state;
    global_state.total_requests_rejected += 1;

    emit!(crate::ScholarshipRejectedEvent {
        scholarship: scholarship_key,
        lecturer: lecturer_key,
        student: student_key,
        amount: request_amount,
        lecturer_response: lecturer_response.clone(),
    });

    msg!(
        "Scholarship request rejected by lecturer {} for student {}. Amount: {}, Reason: {}",
        lecturer_key,
        student_key,
        request_amount,
        lecturer_response
    );

    Ok(())
}

#[event]
pub struct ScholarshipRejectedEvent {
    pub scholarship: Pubkey,
    pub lecturer: Pubkey,
    pub student: Pubkey,
    pub amount: u64,
    pub lecturer_response: String,
}

use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

pub use constants::*;
pub use error::*;
pub use instructions::*;
pub use state::*;
declare_id!("4H4ofPc8YbCmYHUdaKWz6imFVYBpxPdbcqJHmWf9BvvS");

#[program]
pub mod scholarship {

    use super::*;

    pub fn create_scholarship_pool(
        ctx: Context<CreateScholarshipPool>,
        seed: u64,
        amount: u64,
        scholarship_purpose: String,
        max_request_amount: u64,
    ) -> Result<()> {
        create_scholarship_pool::create_scholarship_pool(
            ctx,
            seed,
            amount,
            scholarship_purpose,
            max_request_amount,
        )
    }

    pub fn request_scholarship(
        ctx: Context<RequestScholarship>,
        amount: u64,
        scholarship_purpose: String,
    ) -> Result<()> {
        request_scholarship::request_scholarship(ctx, amount, scholarship_purpose)
    }

    pub fn approve_scholarship(
        ctx: Context<ApproveScholarship>,
        request_index: u8,
        approved_amount: u64,
        lecturer_response: String,
    ) -> Result<()> {
        approve_scholarship::approve_scholarship(
            ctx,
            request_index,
            approved_amount,
            lecturer_response,
        )
    }

    pub fn reject_scholarship(
        ctx: Context<RejectScholarship>,
        request_index: u8,
        lecturer_response: String,
    ) -> Result<()> {
        reject_scholarship::reject_scholarship(ctx, request_index, lecturer_response)
    }

    pub fn withdraw_funds(
        ctx: Context<WithdrawFunds>,
        seed: u64,
        withdraw_amount: u64,
    ) -> Result<()> {
        withdraw_funds::withdraw_funds(ctx, seed, withdraw_amount)
    }
}

use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{
        close_account, transfer_checked, CloseAccount, Mint, TokenAccount, TokenInterface,
        TransferChecked,
    },
};
use crate::error::*;
use crate::state::*;

#[derive(Accounts)]
pub struct ApproveScholarship<'info> {
    #[account(mut)]
    pub lecturer: Signer<'info>,

    #[account(mut)]
    pub student: SystemAccount<'info>,

    #[account(
        mut,
        has_one = lecturer,
        has_one = mint,
        seeds = [b"scholarship", lecturer.key().as_ref(), scholarship.seed.to_le_bytes().as_ref()],
        bump = scholarship.bump,
    )]
    pub scholarship: Account<'info, Scholarship>,

    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = scholarship,
        associated_token::token_program = token_program,
    )]
    pub scholarship_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init_if_needed, 
        payer = lecturer,
        associated_token::mint = mint,
        associated_token::authority = student,
        associated_token::token_program = token_program,
    )]
    pub student_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"global-scholarship-state"],
        bump = global_state.bump
    )]
    pub global_state: Account<'info, GlobalScholarshipState>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn approve_scholarship(
    ctx: Context<ApproveScholarship>, 
    request_index: u8,
    approved_amount: u64,
    lecturer_response: String,
) -> Result<()> {
    msg!("🚀 Starting approve_scholarship with request_index: {}, approved_amount: {}", 
         request_index, approved_amount);

    
    let scholarship_seed = ctx.accounts.scholarship.seed;
    let scholarship_bump = ctx.accounts.scholarship.bump;
    let scholarship_key = ctx.accounts.scholarship.key();
    let lecturer_key = ctx.accounts.lecturer.key();
    let student_key = ctx.accounts.student.key();
    let mint_decimals = ctx.accounts.mint.decimals;
    let index = request_index as usize;

    
    require!(!lecturer_response.is_empty(), ScholarshipError::EmptyResponse);
    require!(lecturer_response.len() <= 200, ScholarshipError::ResponseTooLong);

    
    require!(approved_amount > 0, ScholarshipError::InvalidApprovedAmount);

    
    let seeds = &[
        b"scholarship",
        lecturer_key.as_ref(),
        &scholarship_seed.to_le_bytes()[..],
        &[scholarship_bump],
    ];
    let signer_seeds = [&seeds[..]];

    
    let request_amount;
    {
        let scholarship = &ctx.accounts.scholarship;
        require!(
            index < scholarship.scholarship_requests.len(),
            ScholarshipError::InvalidRequestIndex
        );

        let request = &scholarship.scholarship_requests[index];
        msg!("🎯 Processing request {} with status: {}, requested: {}, approving: {}", 
             index, request.status, request.amount, approved_amount);
        
        
        require!(request.status == 0, ScholarshipError::RequestNotPending);
        require!(request.student == student_key, ScholarshipError::InvalidStudent);
        
        request_amount = request.amount;
        
        
        require!(
            approved_amount <= request_amount,
            ScholarshipError::ApprovedExceedsRequested
        );
    }

    
    {
        let scholarship = &ctx.accounts.scholarship;
        require!(
            approved_amount <= scholarship.available_amount,
            ScholarshipError::InsufficientFunds
        );
    }

    
    msg!("💸 Transferring {} tokens to student (requested: {})", 
         approved_amount, request_amount);
    let scholarship_info = ctx.accounts.scholarship.to_account_info();
    let transfer_accounts = TransferChecked {
        from: ctx.accounts.scholarship_vault.to_account_info(),
        to: ctx.accounts.student_token_account.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        authority: scholarship_info.clone(),
    };

    let transfer_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
        &signer_seeds,
    );

    transfer_checked(transfer_ctx, approved_amount, mint_decimals)?;
    msg!("✅ Transferred {} tokens to student", approved_amount);

    
    let should_close_scholarship;
    {
        let scholarship = &mut ctx.accounts.scholarship;
        let request = &mut scholarship.scholarship_requests[index];
        
        
        request.status = 1; 
        request.approved_amount = approved_amount; 
        request.lecturer_response = lecturer_response.clone();
        
        
        scholarship.available_amount = scholarship.available_amount
            .checked_sub(approved_amount)
            .ok_or(ScholarshipError::CalculationError)?;

        msg!("📊 Scholarship available amount after approval: {}", scholarship.available_amount);

        
        let has_pending_requests = scholarship.scholarship_requests.iter()
            .any(|req| req.status == 0);

        
        ctx.accounts.scholarship_vault.reload()?;
        let remaining_balance = ctx.accounts.scholarship_vault.amount;

        
        let dust_threshold = 1000u64;

        
        should_close_scholarship = scholarship.available_amount == 0 || 
            (remaining_balance <= dust_threshold && !has_pending_requests);

        msg!("🔍 Closure analysis - Available: {}, Balance: {}, Has pending: {}, Should close: {}", 
             scholarship.available_amount, remaining_balance, has_pending_requests, should_close_scholarship);
    }

    
    let global_state = &mut ctx.accounts.global_state;
    global_state.total_requests_approved += 1;
    global_state.total_volume_disbursed = global_state.total_volume_disbursed
        .checked_add(approved_amount)
        .ok_or(ScholarshipError::CalculationError)?;

    
    emit!(crate::ScholarshipApprovedEvent {
        scholarship: scholarship_key,
        lecturer: lecturer_key,
        student: student_key,
        requested_amount: request_amount,
        approved_amount,
        lecturer_response: lecturer_response.clone(),
    });

    
    if should_close_scholarship {
        msg!("🔒 CLOSING scholarship - No more funds or dust amount remaining");
        
        
        let remaining_balance = ctx.accounts.scholarship_vault.amount;
        if remaining_balance > 0 {
            msg!("🧹 Transferring remaining dust: {} tokens to lecturer", remaining_balance);
            
            let dust_accounts = TransferChecked {
                from: ctx.accounts.scholarship_vault.to_account_info(),
                to: ctx.accounts.lecturer.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                authority: scholarship_info.clone(),
            };

            let dust_cpi_context = CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                dust_accounts,
                &signer_seeds,
            );

            transfer_checked(dust_cpi_context, remaining_balance, mint_decimals)?;
        }
        
        
        msg!("🔒 Closing scholarship vault account");
        let close_accounts = CloseAccount {
            account: ctx.accounts.scholarship_vault.to_account_info(),
            destination: ctx.accounts.lecturer.to_account_info(),
            authority: scholarship_info.clone(),
        };
        
        let close_cpi_context = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            close_accounts,
            &signer_seeds,
        );
        close_account(close_cpi_context)?;

        
        global_state.total_scholarships_closed += 1;

        
        let lecturer_starting_lamports = ctx.accounts.lecturer.lamports();
        let scholarship_account_info = ctx.accounts.scholarship.to_account_info();
        let scholarship_lamports = scholarship_account_info.lamports();

        **ctx.accounts.lecturer.lamports.borrow_mut() = lecturer_starting_lamports
            .checked_add(scholarship_lamports)
            .ok_or(ScholarshipError::CalculationError)?;
        **scholarship_account_info.lamports.borrow_mut() = 0;

        let mut scholarship_data = scholarship_account_info.try_borrow_mut_data()?;
        for byte in scholarship_data.iter_mut() {
            *byte = 0;
        }

        emit!(crate::ScholarshipClosedEvent {
            scholarship: scholarship_key,
            lecturer: lecturer_key,
            remaining_amount: 0,
        });

        msg!("✅ Scholarship closed and rent transferred to the lecturer.");
    }

    Ok(())
}

#[event]
pub struct ScholarshipApprovedEvent {
    pub scholarship: Pubkey,
    pub lecturer: Pubkey,
    pub student: Pubkey,
    pub requested_amount: u64,
    pub approved_amount: u64,
    pub lecturer_response: String,
}

#[event]
pub struct ScholarshipClosedEvent {
    pub scholarship: Pubkey,
    pub lecturer: Pubkey,
    pub remaining_amount: u64,
}
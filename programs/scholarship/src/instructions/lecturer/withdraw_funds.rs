use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked},
};

use crate::approve_scholarship::ScholarshipClosedEvent;
use crate::error::ScholarshipError;
use crate::state::{GlobalScholarshipState, Scholarship};

#[derive(Accounts)]
#[instruction(seed: u64)]
pub struct WithdrawFunds<'info> {
    #[account(mut)]
    pub lecturer: Signer<'info>,

    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        has_one = lecturer,
        has_one = mint,
        seeds = [b"scholarship", lecturer.key().as_ref(), seed.to_le_bytes().as_ref()],
        bump = scholarship.bump
    )]
    pub scholarship: Account<'info, Scholarship>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = scholarship,
        associated_token::token_program = token_program,
    )]
    pub scholarship_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = lecturer,
        associated_token::token_program = token_program,
    )]
    pub lecturer_ata: InterfaceAccount<'info, TokenAccount>,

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

pub fn withdraw_funds(
    context: Context<WithdrawFunds>,
    seed: u64,
    withdraw_amount: u64,
) -> Result<()> {
    let scholarship_key = context.accounts.scholarship.key();
    let lecturer_key = context.accounts.lecturer.key();
    let scholarship_seed = context.accounts.scholarship.seed;
    let scholarship_bump = context.accounts.scholarship.bump;
    let vault_amount = context.accounts.scholarship_vault.amount;
    let mint_decimals = context.accounts.mint.decimals;

    let total_reserved: u64 = context
        .accounts
        .scholarship
        .scholarship_requests
        .iter()
        .filter(|request| request.status == 0 || request.status == 1)
        .map(|request| request.amount)
        .sum();

    let available_balance = vault_amount.saturating_sub(total_reserved);

    require!(withdraw_amount > 0, ScholarshipError::InvalidAmount);
    require!(
        withdraw_amount <= context.accounts.scholarship.available_amount,
        ScholarshipError::InsufficientFunds
    );

    let mut should_close_scholarship = false;
    let total_withdraw_amount = withdraw_amount;

    {
        let scholarship = &mut context.accounts.scholarship;

        scholarship.available_amount = scholarship.available_amount.saturating_sub(withdraw_amount);

        let has_active_requests = scholarship
            .scholarship_requests
            .iter()
            .any(|request| request.status == 0 || request.status == 1);

        let remaining_after_withdrawal =
            vault_amount.checked_sub(total_withdraw_amount).unwrap_or(0);

        let safe_exponent = mint_decimals.saturating_sub(3).min(18);
        let dust_threshold = if safe_exponent == 0 {
            1000u64
        } else {
            match 10u64.checked_pow(safe_exponent as u32) {
                Some(value) => value.max(1000),
                None => 1000,
            }
        };

        msg!(
            "Withdrawal calculation: withdraw_amount={}, available_balance={}, total_reserved={}",
            withdraw_amount,
            available_balance,
            total_reserved
        );

        msg!(
            "Calculated dust threshold: {} for {} decimals (safe_exponent: {})",
            dust_threshold,
            mint_decimals,
            safe_exponent
        );

        let withdraw_percentage = if available_balance > 0 {
            (withdraw_amount as u128 * 100) / available_balance as u128
        } else {
            0
        };

        let is_near_complete_withdrawal = withdraw_percentage >= 99;

        msg!(
            "Withdraw percentage: {}%, is_near_complete_withdrawal: {}",
            withdraw_percentage,
            is_near_complete_withdrawal
        );

        should_close_scholarship = !has_active_requests
            && (remaining_after_withdrawal <= dust_threshold || is_near_complete_withdrawal);
    }

    let seeds = &[
        b"scholarship",
        lecturer_key.as_ref(),
        &scholarship_seed.to_le_bytes()[..],
        &[scholarship_bump],
    ];
    let signer_seeds = [&seeds[..]];

    let accounts = TransferChecked {
        from: context.accounts.scholarship_vault.to_account_info(),
        to: context.accounts.lecturer_ata.to_account_info(),
        mint: context.accounts.mint.to_account_info(),
        authority: context.accounts.scholarship.to_account_info(),
    };

    let cpi_context = CpiContext::new_with_signer(
        context.accounts.token_program.to_account_info(),
        accounts,
        &signer_seeds,
    );

    transfer_checked(cpi_context, total_withdraw_amount, mint_decimals)?;

    msg!(
        "Withdraw Amount: {}, Vault Amount: {}, Reserved: {}, Available: {}, Remaining: {}",
        withdraw_amount,
        vault_amount,
        total_reserved,
        available_balance,
        vault_amount.saturating_sub(total_withdraw_amount)
    );

    if should_close_scholarship {
        let safe_exponent = mint_decimals.saturating_sub(3).min(18);
        let dust_threshold = if safe_exponent == 0 {
            1000u64
        } else {
            match 10u64.checked_pow(safe_exponent as u32) {
                Some(value) => value.max(1000),
                None => 1000,
            }
        };

        let remaining_balance = vault_amount.saturating_sub(total_withdraw_amount);
        msg!(
            "Closing scholarship as remaining amount ({}) is below dust threshold ({})",
            remaining_balance,
            dust_threshold
        );

        if remaining_balance > 0 {
            msg!("Transferring remaining dust: {} tokens", remaining_balance);

            let dust_accounts = TransferChecked {
                from: context.accounts.scholarship_vault.to_account_info(),
                to: context.accounts.lecturer_ata.to_account_info(),
                mint: context.accounts.mint.to_account_info(),
                authority: context.accounts.scholarship.to_account_info(),
            };

            let dust_cpi_context = CpiContext::new_with_signer(
                context.accounts.token_program.to_account_info(),
                dust_accounts,
                &signer_seeds,
            );

            transfer_checked(dust_cpi_context, remaining_balance, mint_decimals)?;
            msg!("Dust transfer completed: {} tokens", remaining_balance);
        }

        let global_state = &mut context.accounts.global_state;
        global_state.total_scholarships_closed = global_state
            .total_scholarships_closed
            .checked_add(1)
            .ok_or(ScholarshipError::CalculationError)?;

        let lecturer_starting_lamports = context.accounts.lecturer.lamports();
        let scholarship_account_info = context.accounts.scholarship.to_account_info();
        let scholarship_lamports = scholarship_account_info.lamports();

        **context.accounts.lecturer.lamports.borrow_mut() = lecturer_starting_lamports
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

        msg!("Scholarship account closed and lamports transferred to lecturer");
    } else {
        let remaining_amount = vault_amount.saturating_sub(total_withdraw_amount);

        emit!(crate::PartialWithdrawalEvent {
            scholarship: scholarship_key,
            lecturer: lecturer_key,
            withdraw_amount: total_withdraw_amount,
            remaining_amount: remaining_amount,
        });

        msg!("Scholarship not closed; partial withdrawal performed");
    }

    Ok(())
}

#[event]
pub struct PartialWithdrawalEvent {
    pub scholarship: Pubkey,
    pub lecturer: Pubkey,
    pub withdraw_amount: u64,
    pub remaining_amount: u64,
}

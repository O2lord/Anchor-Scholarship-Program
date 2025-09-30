use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

/// Transfer tokens from one account to another
pub fn transfer_tokens<'info>(
    from: &InterfaceAccount<'info, TokenAccount>,
    to: &InterfaceAccount<'info, TokenAccount>,
    amount: &u64,
    mint: &InterfaceAccount<'info, Mint>,
    authority: &Signer<'info>,
    token_program: &Interface<'info, TokenInterface>,
) -> Result<()> {
    let transfer_accounts = TransferChecked {
        from: from.to_account_info(),
        to: to.to_account_info(),
        mint: mint.to_account_info(),
        authority: authority.to_account_info(),
    };

    let cpi_context = CpiContext::new(token_program.to_account_info(), transfer_accounts);

    transfer_checked(cpi_context, *amount, mint.decimals)
}

/// Update global statistics when a scholarship request is approved
pub fn update_on_approval(
    global_state: &mut Account<'_, crate::GlobalScholarshipState>,
    amount: u64,
) -> Result<()> {
    global_state.total_requests_approved = global_state
        .total_requests_approved
        .checked_add(1)
        .ok_or(crate::ScholarshipError::CalculationError)?;

    global_state.total_volume_disbursed = global_state
        .total_volume_disbursed
        .checked_add(amount)
        .ok_or(crate::ScholarshipError::CalculationError)?;

    Ok(())
}

/// Update global statistics when a scholarship is closed
pub fn update_on_scholarship_close(
    global_state: &mut Account<'_, crate::GlobalScholarshipState>,
) -> Result<()> {
    global_state.total_scholarships_closed = global_state
        .total_scholarships_closed
        .checked_add(1)
        .ok_or(crate::ScholarshipError::CalculationError)?;

    Ok(())
}

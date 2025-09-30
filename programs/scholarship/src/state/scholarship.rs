use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Scholarship {
    pub seed: u64,
    pub lecturer: Pubkey,
    pub mint: Pubkey,
    pub total_amount: u64,
    pub available_amount: u64,
    #[max_len(100)]
    pub scholarship_purpose: String,
    #[max_len(10)]
    pub scholarship_requests: Vec<ScholarshipRequest>,
    pub max_request_amount: u64,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct ScholarshipRequest {
    pub student: Pubkey,
    pub amount: u64,
    pub approved_amount: u64,
    pub timestamp: i64,
    #[max_len(100)]
    pub scholarship_reason: String,
    pub status: u8,
    #[max_len(50)]
    pub lecturer_response: String,
}

#[account]
#[derive(InitSpace)]
pub struct GlobalScholarshipState {
    pub total_scholarships_created: u64,
    pub total_scholarships_closed: u64,
    pub total_requests_approved: u64,
    pub total_requests_rejected: u64,
    pub total_volume_disbursed: u64,
    pub bump: u8,
}

use anchor_lang::prelude::*;

#[error_code]
pub enum ScholarshipError {
    #[msg("Invalid amount specified")]
    InvalidAmount,

    #[msg("Scholarship purpose cannot be empty")]
    EmptyPurpose,

    #[msg("Scholarship purpose is too long (max 300 characters)")]
    PurposeTooLong,

    #[msg("Scholarship reason cannot be empty")]
    EmptyReason,

    #[msg("Scholarship reason is too long (max 300 characters)")]
    ReasonTooLong,

    #[msg("Lecturer response cannot be empty")]
    EmptyResponse,

    #[msg("Lecturer response is too long (max 200 characters)")]
    ResponseTooLong,

    #[msg("Too many scholarship requests (max 100)")]
    TooManyRequests,

    #[msg("Student already has a pending request")]
    PendingRequestExists,

    #[msg("Insufficient funds in scholarship pool")]
    InsufficientFunds,

    #[msg("Invalid request index")]
    InvalidRequestIndex,

    #[msg("Request is not in pending status")]
    RequestNotPending,

    #[msg("Invalid student for this request")]
    InvalidStudent,

    #[msg("Unauthorized access")]
    Unauthorized,

    #[msg("Calculation error occurred")]
    CalculationError,
    #[msg("Invalid max request amount. Must be greater than 0.")]
    InvalidMaxRequestAmount,
    #[msg("Max request amount cannot exceed total scholarship amount.")]
    MaxRequestExceedsTotalAmount,

    #[msg("Requested amount exceeds the maximum allowed per student.")]
    ExceedsMaxRequestAmount,

    #[msg("Invalid approved amount. Must be greater than 0.")]
    InvalidApprovedAmount,

    #[msg("Approved amount cannot exceed the requested amount.")]
    ApprovedExceedsRequested,
}

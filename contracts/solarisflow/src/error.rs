use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum ContractError {
    NotAdmin = 1,
    AlreadyInitialized = 2,
    NotInitialized = 3,
    MerchantAlreadyRegistered = 4,
    MerchantNotRegistered = 5,
    PaymentNotFound = 6,
    PaymentAlreadyExists = 7,
    PaymentArchived = 8,
    InvalidSignature = 9,
    RefundNotFound = 10,
    RefundAlreadyExists = 11,
    RefundExpired = 12,
    RefundAmountExceedsOriginal = 13,
    Unauthorized = 14,
    InvalidAmount = 15,
    InsufficientMerchantBalance = 16,
    MultiSigIncomplete = 17,
    InvalidArguments = 18,
    ContractPaused = 19,
    TokenNotAllowed = 20,
    LargePaymentExceeded = 21,
    MinRefundAmountNotMet = 22,
    PaymentRequestExpired = 23,
    PaymentRequestAlreadyPaid = 24,
    MultiSigExpired = 25,
}

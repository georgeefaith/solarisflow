use soroban_sdk::{contracttype, Address, Env, String, Vec};
use crate::types::{
    MerchantRecord, PaymentRecord, RefundRecord, MultiSigState,
    PaymentRequest, GlobalPaymentStats, MerchantStats
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    Merchant(Address),
    Payment(String),
    Refund(String),
    MultiSig(String),
    PayRequest(String),
    GlobalStats,
    MerchantStats(Address),
    AllowedToken(Address),
    PlatformFeeBps,
    PlatformFeeRecipient,
    LargePaymentThreshold,
    CleanupPeriod,
    MultisigExpiry,
    RefundWindow,
    MinRefund,
    Paused,
    MerchantList,
    AllPayments,
    RefundsForOrder(String),
}

pub fn get_admin(env: &Env) -> Option<Address> {
    env.storage().instance().get(&DataKey::Admin)
}

pub fn set_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&DataKey::Admin, admin);
}

pub fn has_admin(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::Admin)
}

pub fn get_merchant(env: &Env, address: &Address) -> Option<MerchantRecord> {
    env.storage().persistent().get(&DataKey::Merchant(address.clone()))
}

pub fn set_merchant(env: &Env, address: &Address, record: &MerchantRecord) {
    env.storage().persistent().set(&DataKey::Merchant(address.clone()), record);
}

pub fn get_payment(env: &Env, order_id: &String) -> Option<PaymentRecord> {
    env.storage().persistent().get(&DataKey::Payment(order_id.clone()))
}

pub fn set_payment(env: &Env, order_id: &String, record: &PaymentRecord) {
    env.storage().persistent().set(&DataKey::Payment(order_id.clone()), record);
}

pub fn get_refund(env: &Env, refund_id: &String) -> Option<RefundRecord> {
    env.storage().persistent().get(&DataKey::Refund(refund_id.clone()))
}

pub fn set_refund(env: &Env, refund_id: &String, record: &RefundRecord) {
    env.storage().persistent().set(&DataKey::Refund(refund_id.clone()), record);
}

pub fn get_multisig(env: &Env, payment_id: &String) -> Option<MultiSigState> {
    env.storage().persistent().get(&DataKey::MultiSig(payment_id.clone()))
}

pub fn set_multisig(env: &Env, payment_id: &String, state: &MultiSigState) {
    env.storage().persistent().set(&DataKey::MultiSig(payment_id.clone()), state);
}

pub fn get_pay_request(env: &Env, request_id: &String) -> Option<PaymentRequest> {
    env.storage().persistent().get(&DataKey::PayRequest(request_id.clone()))
}

pub fn set_pay_request(env: &Env, request_id: &String, req: &PaymentRequest) {
    env.storage().persistent().set(&DataKey::PayRequest(request_id.clone()), req);
}

pub fn get_global_stats(env: &Env) -> GlobalPaymentStats {
    env.storage().instance().get(&DataKey::GlobalStats).unwrap_or(GlobalPaymentStats {
        total_volume: 0,
        total_payments_count: 0,
        total_refunds_count: 0,
        active_merchants_count: 0,
    })
}

pub fn set_global_stats(env: &Env, stats: &GlobalPaymentStats) {
    env.storage().instance().set(&DataKey::GlobalStats, stats);
}

pub fn get_merchant_stats(env: &Env, merchant: &Address) -> MerchantStats {
    env.storage().persistent().get(&DataKey::MerchantStats(merchant.clone())).unwrap_or(MerchantStats {
        total_volume: 0,
        payments_count: 0,
        refunded_amount: 0,
        refunds_count: 0,
    })
}

pub fn set_merchant_stats(env: &Env, merchant: &Address, stats: &MerchantStats) {
    env.storage().persistent().set(&DataKey::MerchantStats(merchant.clone()), stats);
}

pub fn is_token_allowed(env: &Env, token: &Address) -> bool {
    // If no tokens are specified, default to allowing all (or gating, let's allow by default unless explicitly configured)
    env.storage().instance().get(&DataKey::AllowedToken(token.clone())).unwrap_or(true)
}

pub fn set_token_allowed(env: &Env, token: &Address, allowed: bool) {
    env.storage().instance().set(&DataKey::AllowedToken(token.clone()), &allowed);
}

pub fn get_platform_fee_bps(env: &Env) -> u32 {
    env.storage().instance().get(&DataKey::PlatformFeeBps).unwrap_or(0)
}

pub fn set_platform_fee_bps(env: &Env, bps: u32) {
    env.storage().instance().set(&DataKey::PlatformFeeBps, &bps);
}

pub fn get_platform_fee_recipient(env: &Env) -> Option<Address> {
    env.storage().instance().get(&DataKey::PlatformFeeRecipient)
}

pub fn set_platform_fee_recipient(env: &Env, recipient: &Address) {
    env.storage().instance().set(&DataKey::PlatformFeeRecipient, recipient);
}

pub fn get_large_payment_threshold(env: &Env) -> i128 {
    env.storage().instance().get(&DataKey::LargePaymentThreshold).unwrap_or(i128::MAX)
}

pub fn set_large_payment_threshold(env: &Env, threshold: i128) {
    env.storage().instance().set(&DataKey::LargePaymentThreshold, &threshold);
}

pub fn get_cleanup_period(env: &Env) -> u64 {
    env.storage().instance().get(&DataKey::CleanupPeriod).unwrap_or(2592000) // Default 30 days
}

pub fn set_cleanup_period(env: &Env, period: u64) {
    env.storage().instance().set(&DataKey::CleanupPeriod, &period);
}

pub fn get_multisig_expiry(env: &Env) -> u64 {
    env.storage().instance().get(&DataKey::MultisigExpiry).unwrap_or(604800) // Default 7 days
}

pub fn set_multisig_expiry(env: &Env, expiry: u64) {
    env.storage().instance().set(&DataKey::MultisigExpiry, &expiry);
}

pub fn get_refund_window(env: &Env) -> u64 {
    env.storage().instance().get(&DataKey::RefundWindow).unwrap_or(2592000) // Default 30 days
}

pub fn set_refund_window(env: &Env, window: u64) {
    env.storage().instance().set(&DataKey::RefundWindow, &window);
}

pub fn get_min_refund(env: &Env) -> i128 {
    env.storage().instance().get(&DataKey::MinRefund).unwrap_or(100) // Default 100 stroops
}

pub fn set_min_refund(env: &Env, amount: i128) {
    env.storage().instance().set(&DataKey::MinRefund, &amount);
}

pub fn is_paused(env: &Env) -> bool {
    env.storage().instance().get(&DataKey::Paused).unwrap_or(false)
}

pub fn set_paused(env: &Env, paused: bool) {
    env.storage().instance().set(&DataKey::Paused, &paused);
}

pub fn get_merchant_list(env: &Env) -> Vec<Address> {
    env.storage().persistent().get(&DataKey::MerchantList).unwrap_or_else(|| Vec::new(env))
}

pub fn set_merchant_list(env: &Env, list: &Vec<Address>) {
    env.storage().persistent().set(&DataKey::MerchantList, list);
}

pub fn get_all_payments(env: &Env) -> Vec<String> {
    env.storage().persistent().get(&DataKey::AllPayments).unwrap_or_else(|| Vec::new(env))
}

pub fn set_all_payments(env: &Env, payments: &Vec<String>) {
    env.storage().persistent().set(&DataKey::AllPayments, payments);
}

pub fn get_refunds_for_order(env: &Env, order_id: &String) -> Vec<String> {
    env.storage().persistent().get(&DataKey::RefundsForOrder(order_id.clone())).unwrap_or_else(|| Vec::new(env))
}

pub fn set_refunds_for_order(env: &Env, order_id: &String, refunds: &Vec<String>) {
    env.storage().persistent().set(&DataKey::RefundsForOrder(order_id.clone()), refunds);
}

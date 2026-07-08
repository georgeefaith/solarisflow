use soroban_sdk::{Env, Bytes, BytesN, Address, String, Vec};

pub fn verify_signature(
    env: &Env,
    public_key: &BytesN<32>,
    message: &Bytes,
    signature: &BytesN<64>,
) -> bool {
    env.crypto().ed25519_verify(public_key, message, signature).is_ok()
}

pub fn serialize_payment_payload(
    env: &Env,
    order_id: &String,
    merchant_address: &Address,
    token_address: &Address,
    amount: i128,
    memo: &String,
) -> Bytes {
    use soroban_sdk::xdr::ToXdr;
    (order_id.clone(), merchant_address.clone(), token_address.clone(), amount, memo.clone()).to_xdr(env)
}

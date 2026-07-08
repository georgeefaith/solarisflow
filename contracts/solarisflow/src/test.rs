#![cfg(test)]

use crate::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, BytesN, Env, String, Vec, Symbol,
};
use ed25519_dalek::{SigningKey, Signer};
use rand::rngs::OsRng;

fn setup_test_env() -> (Env, SolarisFlowContractClient<'static>, Address, Address, Address, Address, token::Client<'static>) {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, SolarisFlowContract);
    let client = SolarisFlowContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let merchant = Address::generate(&env);
    let payer = Address::generate(&env);

    let token_admin = Address::generate(&env);
    let token_address = env.register_stellar_asset_contract(token_admin);
    let token_client = token::Client::new(&env, &token_address);

    token_client.mint(&payer, &10000);
    token_client.mint(&merchant, &5000); 

    client.set_admin(&admin);

    (env, client, admin, merchant, payer, token_address, token_client)
}

#[test]
fn test_successful_payment_with_signature() {
    let (env, client, _admin, merchant, payer, token_address, token_client) = setup_test_env();

    client.register_merchant(
        &merchant,
        &String::from_str(&env, "Store"),
        &String::from_str(&env, "Retail Shop"),
        &String::from_str(&env, "shop@test.com"),
        &MerchantCategory::Retail,
    );

    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = signing_key.verifying_key();

    let order_id = String::from_str(&env, "ORDER_123");
    let memo = String::from_str(&env, "Invoice #1");

    let message = helper::serialize_payment_payload(&env, &order_id, &merchant, &token_address, 1000, &memo);
    let mut msg_buf = std::vec![0u8; message.len() as usize];
    message.copy_into_slice(&mut msg_buf);

    let signature_obj = signing_key.sign(&msg_buf);
    let signature_bytes = signature_obj.to_bytes();
    let public_key_bytes = verifying_key.to_bytes();

    let signature_val = BytesN::from_array(&env, &signature_bytes);
    let public_key_val = BytesN::from_array(&env, &public_key_bytes);

    client.process_payment_with_signature(
        &payer,
        &order_id,
        &merchant,
        &token_address,
        &1000,
        &memo,
        &None,
        &signature_val,
        &public_key_val,
    );

    assert_eq!(token_client.balance(&payer), 9000);
    assert_eq!(token_client.balance(&merchant), 6000); 
}

#[test]
fn test_successful_refund_flow() {
    let (env, client, _admin, merchant, payer, token_address, token_client) = setup_test_env();

    client.register_merchant(
        &merchant,
        &String::from_str(&env, "Store"),
        &String::from_str(&env, "Retail Shop"),
        &String::from_str(&env, "shop@test.com"),
        &MerchantCategory::Retail,
    );

    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = signing_key.verifying_key();

    let order_id = String::from_str(&env, "ORDER_123");
    let memo = String::from_str(&env, "Invoice #1");
    let message = helper::serialize_payment_payload(&env, &order_id, &merchant, &token_address, 1000, &memo);
    let mut msg_buf = std::vec![0u8; message.len() as usize];
    message.copy_into_slice(&mut msg_buf);

    let sig_val = BytesN::from_array(&env, &signing_key.sign(&msg_buf).to_bytes());
    let pub_val = BytesN::from_array(&env, &verifying_key.to_bytes());

    client.process_payment_with_signature(&payer, &order_id, &merchant, &token_address, &1000, &memo, &None, &sig_val, &pub_val);

    let refund_id = String::from_str(&env, "REFUND_1");
    client.initiate_refund(&payer, &refund_id, &order_id, &500, &String::from_str(&env, "item damaged"));
    client.approve_refund(&merchant, &refund_id);
    client.execute_refund(&refund_id);

    assert_eq!(token_client.balance(&payer), 9500);
    assert_eq!(token_client.balance(&merchant), 5500);
}

#[test]
fn test_payment_request_flow() {
    let (env, client, _admin, merchant, payer, token_address, token_client) = setup_test_env();

    client.register_merchant(
        &merchant,
        &String::from_str(&env, "Store"),
        &String::from_str(&env, "Retail Shop"),
        &String::from_str(&env, "shop@test.com"),
        &MerchantCategory::Retail,
    );

    let req_id = String::from_str(&env, "REQ_001");
    client.create_payment_request(&merchant, &req_id, &token_address, &1500, &String::from_str(&env, "Pay Request"), &3600);

    client.pay_payment_request(&payer, &req_id);

    assert_eq!(token_client.balance(&payer), 8500);
    assert_eq!(token_client.balance(&merchant), 6500);
}

#[test]
#[should_panic(expected = "Contract is paused")]
fn test_pause_contract_reverts() {
    let (env, client, admin, merchant, payer, token_address, _token_client) = setup_test_env();

    client.register_merchant(
        &merchant,
        &String::from_str(&env, "Store"),
        &String::from_str(&env, "Retail Shop"),
        &String::from_str(&env, "shop@test.com"),
        &MerchantCategory::Retail,
    );

    client.pause_contract(&admin);

    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = signing_key.verifying_key();

    let order_id = String::from_str(&env, "ORDER_123");
    let memo = String::from_str(&env, "Invoice #1");
    let message = helper::serialize_payment_payload(&env, &order_id, &merchant, &token_address, 1000, &memo);
    let mut msg_buf = std::vec![0u8; message.len() as usize];
    message.copy_into_slice(&mut msg_buf);

    let sig_val = BytesN::from_array(&env, &signing_key.sign(&msg_buf).to_bytes());
    let pub_val = BytesN::from_array(&env, &verifying_key.to_bytes());

    client.process_payment_with_signature(&payer, &order_id, &merchant, &token_address, &1000, &memo, &None, &sig_val, &pub_val);
}

#[test]
fn test_platform_fee_deduction() {
    let (env, client, admin, merchant, payer, token_address, token_client) = setup_test_env();

    client.register_merchant(
        &merchant,
        &String::from_str(&env, "Store"),
        &String::from_str(&env, "Retail Shop"),
        &String::from_str(&env, "shop@test.com"),
        &MerchantCategory::Retail,
    );

    let fee_recipient = Address::generate(&env);
    client.set_platform_fee(&admin, &250, &fee_recipient);

    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = signing_key.verifying_key();

    let order_id = String::from_str(&env, "ORDER_123");
    let memo = String::from_str(&env, "Invoice #1");
    let message = helper::serialize_payment_payload(&env, &order_id, &merchant, &token_address, 1000, &memo);
    let mut msg_buf = std::vec![0u8; message.len() as usize];
    message.copy_into_slice(&mut msg_buf);

    let sig_val = BytesN::from_array(&env, &signing_key.sign(&msg_buf).to_bytes());
    let pub_val = BytesN::from_array(&env, &verifying_key.to_bytes());

    client.process_payment_with_signature(&payer, &order_id, &merchant, &token_address, &1000, &memo, &None, &sig_val, &pub_val);

    assert_eq!(token_client.balance(&fee_recipient), 25);
    assert_eq!(token_client.balance(&merchant), 5975); 
    assert_eq!(token_client.balance(&payer), 9000); 
}

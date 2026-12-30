#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, token, Address, Env, String};

macro_rules! setup {
    () => {{
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let sac = env.register_stellar_asset_contract_v2(admin.clone());
        let token_client = token::Client::new(&env, &sac.address());
        let buyer = Address::generate(&env);
        let seller = Address::generate(&env);
        let arbiter = Address::generate(&env);
        token::StellarAssetClient::new(&env, &sac.address()).mint(&buyer, &1_000);
        let id = env.register(AgentEscrow, ());
        let client = AgentEscrowClient::new(&env, &id);
        (env, client, buyer, seller, arbiter, sac.address(), token_client)
    }};
}

#[test]
fn release_pays_seller_and_records_evidence() {
    let (env, client, buyer, seller, arbiter, token_addr, token_client) = setup!();
    let inv = String::from_str(&env, "inv-001");
    client.create(&inv, &buyer, &seller, &arbiter, &token_addr, &400);
    assert_eq!(token_client.balance(&buyer), 600);
    client.release(&inv, &String::from_str(&env, "sha256:evidence1"));
    assert_eq!(token_client.balance(&seller), 400);
    let esc = client.get(&inv);
    assert_eq!(esc.status, Status::Released);
    assert_eq!(esc.evidence_hash, String::from_str(&env, "sha256:evidence1"));
    assert!(client.try_release(&inv, &String::from_str(&env, "x")).is_err());
}

#[test]
fn refund_returns_to_buyer() {
    let (env, client, buyer, seller, arbiter, token_addr, token_client) = setup!();
    let inv = String::from_str(&env, "inv-002");
    client.create(&inv, &buyer, &seller, &arbiter, &token_addr, &250);
    client.refund(&inv);
    assert_eq!(token_client.balance(&buyer), 1_000);
    assert_eq!(token_client.balance(&seller), 0);
    assert_eq!(client.get(&inv).status, Status::Refunded);
}

#[test]
fn duplicate_invoice_rejected() {
    let (env, client, buyer, seller, arbiter, token_addr, _t) = setup!();
    let inv = String::from_str(&env, "inv-003");
    client.create(&inv, &buyer, &seller, &arbiter, &token_addr, &100);
    assert!(client.try_create(&inv, &buyer, &seller, &arbiter, &token_addr, &100).is_err());
}

#[test]
fn zero_amount_rejected() {
    let (env, client, buyer, seller, arbiter, token_addr, _t) = setup!();
    let inv = String::from_str(&env, "inv-zero");
    assert!(client.try_create(&inv, &buyer, &seller, &arbiter, &token_addr, &0).is_err());
}

#[test]
fn unknown_invoice_rejected() {
    let (env, client, _b, _s, _a, _t, _tc) = setup!();
    let inv = String::from_str(&env, "inv-missing");
    assert!(client.try_release(&inv, &String::from_str(&env, "x")).is_err());
    assert!(client.try_refund(&inv).is_err());
    assert!(client.try_get(&inv).is_err());
}

#[test]
fn settled_escrow_cannot_move_again() {
    let (env, client, buyer, seller, arbiter, token_addr, _t) = setup!();
    let inv = String::from_str(&env, "inv-settled");
    client.create(&inv, &buyer, &seller, &arbiter, &token_addr, &100);
    client.refund(&inv);
    assert!(client.try_refund(&inv).is_err());
    assert!(client.try_release(&inv, &String::from_str(&env, "late")).is_err());
}

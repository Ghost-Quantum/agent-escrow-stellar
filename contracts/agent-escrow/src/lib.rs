#![no_std]
//! Agent Commerce Escrow — feasibility spike for Stellar Instawards.
//! Maps a Superintelligence Labs commerce invoice to on-chain escrow:
//! buyer funds escrow for an invoice id, release to seller requires buyer
//! approval with an evidence hash, refund requires the named arbiter
//! (dispute path). Testnet spike only: no mainnet, no custody claims.
use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env,
    String,
};

/// ~30 days of ledgers (5s/ledger): keep escrow state alive past demo windows.
const TTL_EXTEND_TO: u32 = 518_400;
const TTL_THRESHOLD: u32 = 100_000;

#[contractevent]
pub struct Created { pub invoice_id: String, pub buyer: Address, pub seller: Address, pub amount: i128 }
#[contractevent]
pub struct Released { pub invoice_id: String, pub seller: Address, pub amount: i128, pub evidence_hash: String }
#[contractevent]
pub struct Refunded { pub invoice_id: String, pub buyer: Address, pub amount: i128 }

#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub enum Status { Funded, Released, Refunded }

#[derive(Clone)]
#[contracttype]
pub struct Escrow {
    pub buyer: Address,
    pub seller: Address,
    pub arbiter: Address,
    pub token: Address,
    pub amount: i128,
    pub status: Status,
    pub evidence_hash: String,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyExists = 1,
    NotFound = 2,
    NotFunded = 3,
    BadAmount = 4,
}

#[contracttype]
enum DataKey { Escrow(String) }

#[contract]
pub struct AgentEscrow;

#[contractimpl]
impl AgentEscrow {
    pub fn create(env: Env, invoice_id: String, buyer: Address, seller: Address,
                  arbiter: Address, token: Address, amount: i128) -> Result<(), Error> {
        buyer.require_auth();
        if amount <= 0 { return Err(Error::BadAmount); }
        let key = DataKey::Escrow(invoice_id.clone());
        if env.storage().persistent().has(&key) { return Err(Error::AlreadyExists); }
        token::TokenClient::new(&env, &token).transfer(&buyer, &env.current_contract_address(), &amount);
        env.storage().persistent().set(&key, &Escrow {
            buyer: buyer.clone(), seller: seller.clone(), arbiter, token, amount,
            status: Status::Funded,
            evidence_hash: String::from_str(&env, ""),
        });
        env.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
        Created { invoice_id, buyer, seller, amount }.publish(&env);
        Ok(())
    }

    pub fn release(env: Env, invoice_id: String, evidence_hash: String) -> Result<(), Error> {
        let key = DataKey::Escrow(invoice_id.clone());
        let mut esc: Escrow = env.storage().persistent().get(&key).ok_or(Error::NotFound)?;
        esc.buyer.require_auth();
        if esc.status != Status::Funded { return Err(Error::NotFunded); }
        esc.status = Status::Released;
        esc.evidence_hash = evidence_hash.clone();
        env.storage().persistent().set(&key, &esc);
        env.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
        token::TokenClient::new(&env, &esc.token).transfer(&env.current_contract_address(), &esc.seller, &esc.amount);
        Released { invoice_id, seller: esc.seller.clone(), amount: esc.amount, evidence_hash }.publish(&env);
        Ok(())
    }

    pub fn refund(env: Env, invoice_id: String) -> Result<(), Error> {
        let key = DataKey::Escrow(invoice_id.clone());
        let mut esc: Escrow = env.storage().persistent().get(&key).ok_or(Error::NotFound)?;
        esc.arbiter.require_auth();
        if esc.status != Status::Funded { return Err(Error::NotFunded); }
        esc.status = Status::Refunded;
        env.storage().persistent().set(&key, &esc);
        env.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
        token::TokenClient::new(&env, &esc.token).transfer(&env.current_contract_address(), &esc.buyer, &esc.amount);
        Refunded { invoice_id, buyer: esc.buyer.clone(), amount: esc.amount }.publish(&env);
        Ok(())
    }

    pub fn get(env: Env, invoice_id: String) -> Result<Escrow, Error> {
        env.storage().persistent().get(&DataKey::Escrow(invoice_id)).ok_or(Error::NotFound)
    }
}

mod test;

#![no_std]
use soroban_sdk::{
    contract, contractevent, contractimpl, contracttype, token, Address, BytesN, Env,
};

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct WifiSession {
    pub commuter: Address,
    pub host: Address,
    pub rate_per_minute: i128,
    pub locked_amount: i128,
    pub start_time: u64,
    pub max_duration_minutes: u64,
    pub active: bool,
}

#[contracttype]
pub enum DataKey {
    Session(BytesN<32>), // Keyed by session_id
    TokenAddress,
}

#[contractevent]
#[derive(Clone, Debug, PartialEq)]
pub struct SessionStarted {
    pub session_id: BytesN<32>,
    pub host: Address,
    pub commuter: Address,
    pub total_deposit: i128,
}

#[contractevent]
#[derive(Clone, Debug, PartialEq)]
pub struct SessionEnded {
    pub session_id: BytesN<32>,
    pub host: Address,
    pub commuter: Address,
    pub host_payout: i128,
    pub commuter_refund: i128,
}

const SECONDS_PER_MINUTE: u64 = 60;

#[contract]
pub struct NetHopContract;

#[contractimpl]
impl NetHopContract {
    /// Initializes the contract with the USDC token contract address.
    pub fn initialize(env: Env, token_address: Address) {
        if env.storage().instance().has(&DataKey::TokenAddress) {
            panic!("Already initialized");
        }
        env.storage().instance().set(&DataKey::TokenAddress, &token_address);
    }

    /// Commuter deposits USDC into escrow to start a Wi-Fi session.
    pub fn start_session(
        env: Env,
        session_id: BytesN<32>,
        commuter: Address,
        host: Address,
        rate_per_minute: i128,
        max_duration_minutes: u64,
    ) {
        commuter.require_auth();

        let session_key = DataKey::Session(session_id.clone());
        if env.storage().persistent().has(&session_key) {
            panic!("Session ID already active");
        }

        let total_deposit = rate_per_minute
            .checked_mul(max_duration_minutes as i128)
            .expect("Overflow calculating total deposit");

        let token_address: Address = env
            .storage()
            .instance()
            .get(&DataKey::TokenAddress)
            .expect("Contract not initialized");

        let client = token::Client::new(&env, &token_address);
        // Transfer USDC from commuter into this contract's escrow balance
        client.transfer(&commuter, &env.current_contract_address(), &total_deposit);

        let new_session = WifiSession {
            commuter: commuter.clone(),
            host: host.clone(),
            rate_per_minute,
            locked_amount: total_deposit,
            start_time: env.ledger().timestamp(),
            max_duration_minutes,
            active: true,
        };

        env.storage().persistent().set(&session_key, &new_session);

        // Emit typed contract event
        SessionStarted {
            session_id,
            host,
            commuter,
            total_deposit,
        }
        .publish(&env);
    }

    /// Host or commuter ends the session, releasing earned USDC to host and refunding leftover to commuter.
    pub fn end_session(env: Env, session_id: BytesN<32>, caller: Address) {
        caller.require_auth();

        let session_key = DataKey::Session(session_id.clone());
        let mut session: WifiSession = env
            .storage()
            .persistent()
            .get(&session_key)
            .expect("Session not found");

        if !session.active {
            panic!("Session already terminated");
        }

        // Verify that caller is either the host or the commuter
        if caller != session.host && caller != session.commuter {
            panic!("Unauthorized caller");
        }

        let current_time = env.ledger().timestamp();
        let elapsed_seconds = current_time.saturating_sub(session.start_time);

        // Ceil division: count partial minutes as full minutes used
        let mut minutes_used = (elapsed_seconds + SECONDS_PER_MINUTE - 1) / SECONDS_PER_MINUTE;
        if minutes_used > session.max_duration_minutes {
            minutes_used = session.max_duration_minutes;
        }

        let host_payout = (minutes_used as i128)
            .checked_mul(session.rate_per_minute)
            .expect("Payout overflow");

        let commuter_refund = session.locked_amount.saturating_sub(host_payout);

        session.active = false;
        env.storage().persistent().set(&session_key, &session);

        let token_address: Address = env
            .storage()
            .instance()
            .get(&DataKey::TokenAddress)
            .expect("Contract not initialized");

        let client = token::Client::new(&env, &token_address);

        // Transfer earned amount to host
        if host_payout > 0 {
            client.transfer(&env.current_contract_address(), &session.host, &host_payout);
        }

        // Refund unused funds back to commuter
        if commuter_refund > 0 {
            client.transfer(
                &env.current_contract_address(),
                &session.commuter,
                &commuter_refund,
            );
        }

        // Emit typed contract event
        SessionEnded {
            session_id,
            host: session.host,
            commuter: session.commuter,
            host_payout,
            commuter_refund,
        }
        .publish(&env);
    }

    /// Read-only method to inspect an active or past Wi-Fi session.
    pub fn get_session(env: Env, session_id: BytesN<32>) -> WifiSession {
        let session_key = DataKey::Session(session_id);
        env.storage()
            .persistent()
            .get(&session_key)
            .expect("Session does not exist")
    }
}

#[cfg(test)]
mod test;
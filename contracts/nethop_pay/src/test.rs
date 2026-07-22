#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{AdminClient as TokenAdminClient, Client as TokenClient},
    Address, BytesN, Env,
};

fn setup_test<'a>(
    env: &'a Env,
) -> (
    NetHopContractClient<'a>,
    TokenClient<'a>,
    TokenAdminClient<'a>,
    Address,
    Address,
) {
    env.mock_all_signatures();

    let contract_id = env.register_contract(None, NetHopContract);
    let nethop_client = NetHopContractClient::new(env, &contract_id);

    let token_admin = Address::generate(env);
    let token_contract_id = env.register_stellar_asset_contract(token_admin.clone());
    let token_client = TokenClient::new(env, &token_contract_id);
    let token_admin_client = TokenAdminClient::new(env, &token_contract_id);

    nethop_client.initialize(&token_contract_id);

    let commuter = Address::generate(env);
    let host = Address::generate(env);

    // Mint 100 USDC (in stroops: 100 * 10^7) to the commuter
    token_admin_client.mint(&commuter, &1_000_000_000);

    (nethop_client, token_client, token_admin_client, commuter, host)
}

#[test]
fn test_1_happy_path_start_and_end_session() {
    let env = Env::default();
    let (client, token_client, _, commuter, host) = setup_test(&env);

    let session_id = BytesN::from_array(&env, &[1u8; 32]);
    let rate_per_minute: i128 = 1_000_000; // 0.1 USDC per min
    let max_duration = 10; // 10 minutes total deposit = 10_000_000

    // 1. Commuter starts session
    client.start_session(&session_id, &commuter, &host, &rate_per_minute, &max_duration);

    // Verify deposit deducted from commuter
    assert_eq!(token_client.balance(&commuter), 990_000_000);

    // Fast-forward time by 5 minutes (300 seconds)
    env.ledger().set_timestamp(env.ledger().timestamp() + 300);

    // 2. Host closes session after 5 minutes
    client.end_session(&session_id, &host);

    // Host receives 5 mins * 1_000_000 = 5_000_000
    // Commuter gets 5 mins refund = 5_000_000
    assert_eq!(token_client.balance(&host), 5_000_000);
    assert_eq!(token_client.balance(&commuter), 995_000_000);
}

#[test]
#[should_panic(expected = "Session ID already active")]
fn test_2_edge_case_duplicate_session_id() {
    let env = Env::default();
    let (client, _, _, commuter, host) = setup_test(&env);

    let session_id = BytesN::from_array(&env, &[7u8; 32]);
    let rate = 1_000_000;

    // First attempt works
    client.start_session(&session_id, &commuter, &host, &rate, &5);

    // Second attempt with same ID should panic
    client.start_session(&session_id, &commuter, &host, &rate, &5);
}

#[test]
fn test_3_state_verification_after_session_creation() {
    let env = Env::default();
    let (client, _, _, commuter, host) = setup_test(&env);

    let session_id = BytesN::from_array(&env, &[9u8; 32]);
    let rate = 2_000_000;
    let duration = 15;

    env.ledger().set_timestamp(1_700_000_000);

    client.start_session(&session_id, &commuter, &host, &rate, &duration);

    // Fetch on-chain state and assert equality
    let session = client.get_session(&session_id);

    assert_eq!(session.commuter, commuter);
    assert_eq!(session.host, host);
    assert_eq!(session.rate_per_minute, rate);
    assert_eq!(session.locked_amount, 30_000_000);
    assert_eq!(session.start_time, 1_700_000_000);
    assert_eq!(session.max_duration_minutes, duration);
    assert_eq!(session.active, true);
}

#[test]
#[should_panic(expected = "Session already terminated")]
fn test_4_double_close_prevention() {
    let env = Env::default();
    let (client, _, _, commuter, host) = setup_test(&env);

    let session_id = BytesN::from_array(&env, &[3u8; 32]);

    client.start_session(&session_id, &commuter, &host, &1_000_000, &10);
    client.end_session(&session_id, &host);

    // Second closure must fail
    client.end_session(&session_id, &host);
}

#[test]
fn test_5_full_duration_payout_cap() {
    let env = Env::default();
    let (client, token_client, _, commuter, host) = setup_test(&env);

    let session_id = BytesN::from_array(&env, &[4u8; 32]);
    let rate = 1_000_000;
    let max_duration = 5; // Locked 5_000_000

    client.start_session(&session_id, &commuter, &host, &rate, &max_duration);

    // Advance time by 20 minutes (exceeding max_duration)
    env.ledger().set_timestamp(env.ledger().timestamp() + 1200);

    client.end_session(&session_id, &host);

    // Host receives at most max_duration * rate (5_000_000)
    assert_eq!(token_client.balance(&host), 5_000_000);
    assert_eq!(token_client.balance(&commuter), 995_000_000);
}
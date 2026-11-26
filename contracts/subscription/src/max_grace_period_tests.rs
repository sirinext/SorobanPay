#![cfg(test)]

use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::StellarAssetClient,
    Address, Env,
};

use crate::{
    error::ContractError,
    SubscriptionProtocol, SubscriptionProtocolClient, MAX_GRACE_PERIOD,
};

struct Harness {
    env: Env,
    client: SubscriptionProtocolClient,
    subscriber: Address,
    merchant: Address,
    token: Address,
}

impl Harness {
    fn new() -> Self {
        let env = Env::default();
        env.mock_all_auths();
        env.ledger().with_mut(|l| l.timestamp = 1_700_000_000_u64);

        let admin = Address::generate(&env);
        let subscriber = Address::generate(&env);
        let merchant = Address::generate(&env);

        let token = env.register_stellar_asset_contract_v2(admin.clone()).address();
        StellarAssetClient::new(&env, &token).mint(&subscriber, &100_000_000_i128);

        let contract_id = env.register_contract(None, SubscriptionProtocol);
        let client = SubscriptionProtocolClient::new(&env, &contract_id);
        client.initialize(&admin);

        Harness {
            env,
            client,
            subscriber,
            merchant,
            token,
        }
    }
}

#[test]
fn test_subscribe_succeeds_with_valid_grace_period() {
    let h = Harness::new();
    let interval = 86_400 * 7; // 7 days
    let grace_period = Some(86_400 * 2); // 2 days <= interval and <= MAX_GRACE_PERIOD

    let res = h.client.try_subscribe(
        &h.subscriber,
        &h.merchant,
        &h.token,
        &1_000_000_i128,
        &interval,
        &false,
        &grace_period,
    );

    assert!(res.is_ok());
}

#[test]
fn test_subscribe_fails_when_grace_period_exceeds_max_grace_period() {
    let h = Harness::new();
    let interval = 86_400 * 60; // 60 days
    let excessive_grace_period = Some(MAX_GRACE_PERIOD + 1);

    let res = h.client.try_subscribe(
        &h.subscriber,
        &h.merchant,
        &h.token,
        &1_000_000_i128,
        &interval,
        &false,
        &excessive_grace_period,
    );

    assert_eq!(res, Err(Ok(ContractError::GracePeriodTooLong)));
}

#[test]
fn test_subscribe_fails_when_grace_period_exceeds_interval() {
    let h = Harness::new();
    let interval = 86_400 * 2; // 2 days
    let excessive_for_interval = Some(86_400 * 3); // 3 days > interval

    let res = h.client.try_subscribe(
        &h.subscriber,
        &h.merchant,
        &h.token,
        &1_000_000_i128,
        &interval,
        &false,
        &excessive_for_interval,
    );

    assert_eq!(res, Err(Ok(ContractError::GracePeriodTooLong)));
}

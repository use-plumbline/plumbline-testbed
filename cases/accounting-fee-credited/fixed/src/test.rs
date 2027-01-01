use super::*;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::token::{StellarAssetClient, TokenClient};

/// Two savers who have each deposited everything they had, 1000.
fn two_savers(env: &Env) -> (SavingsClient<'_>, TokenClient<'_>, [Address; 2]) {
    env.mock_all_auths();
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(env))
        .address();
    let id = env.register(Savings, (&token, Address::generate(env)));
    let client = SavingsClient::new(env, &id);
    let savers = [Address::generate(env), Address::generate(env)];
    for saver in &savers {
        StellarAssetClient::new(env, &token).mint(saver, &1000);
        client.deposit(saver, &1000);
    }
    (client, TokenClient::new(env, &token), savers)
}

#[test]
fn every_saver_can_be_paid() {
    let env = Env::default();
    let (client, token, [first, last]) = two_savers(&env);

    client.withdraw(&first);
    client.withdraw(&last);

    assert_eq!(token.balance(&first), 990);
    assert_eq!(token.balance(&last), 990);
    assert_eq!(token.balance(&client.address), 0);
}

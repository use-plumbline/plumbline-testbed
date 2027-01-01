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
fn the_last_saver_cannot_be_paid() {
    let env = Env::default();
    let (client, token, [first, last]) = two_savers(&env);
    // It owes 2000 and holds 1980.
    assert_eq!(client.balance(&first) + client.balance(&last), 2000);
    assert_eq!(token.balance(&client.address), 1980);

    client.withdraw(&first);

    assert!(client.try_withdraw(&last).is_err());
    assert_eq!(token.balance(&last), 0);
}

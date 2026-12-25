use super::*;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::token::{StellarAssetClient, TokenClient};

/// A treasury holding 1000, with authorization mocked only while funding it.
fn funded(env: &Env, owner: &Address) -> (Address, Address) {
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(env))
        .address();
    let id = env.register(Treasury, (owner.clone(), token.clone()));
    env.mock_all_auths();
    StellarAssetClient::new(env, &token).mint(&id, &1000);
    env.set_auths(&[]);
    (id, token)
}

#[test]
fn only_the_owner_can_pay_out() {
    let env = Env::default();
    let (owner, stranger) = (Address::generate(&env), Address::generate(&env));
    let (id, token) = funded(&env, &owner);
    let client = TreasuryClient::new(&env, &id);

    assert!(client.try_pay(&stranger, &1000).is_err());
    assert_eq!(TokenClient::new(&env, &token).balance(&id), 1000);

    env.mock_all_auths();
    client.pay(&stranger, &400);
    assert_eq!(env.auths()[0].0, owner);
    assert_eq!(TokenClient::new(&env, &token).balance(&stranger), 400);
}

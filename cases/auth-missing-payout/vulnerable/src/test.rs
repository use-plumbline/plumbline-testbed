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
fn a_stranger_empties_the_treasury() {
    let env = Env::default();
    let stranger = Address::generate(&env);
    let (id, token) = funded(&env, &Address::generate(&env));

    TreasuryClient::new(&env, &id).pay(&stranger, &1000);

    assert_eq!(TokenClient::new(&env, &token).balance(&stranger), 1000);
}

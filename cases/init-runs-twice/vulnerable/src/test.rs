use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn a_second_initialize_takes_the_contract() {
    let env = Env::default();
    env.mock_all_auths();
    let stranger = Address::generate(&env);
    let client = RegistryClient::new(&env, &env.register(Registry, ()));
    client.initialize(&Address::generate(&env));

    client.initialize(&stranger);

    assert_eq!(client.admin(), Some(stranger));
}

use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn anyone_can_replace_the_admin() {
    let env = Env::default();
    let stranger = Address::generate(&env);
    let id = env.register(Registry, (Address::generate(&env),));

    // No authorization is mocked, and the call still succeeds.
    RegistryClient::new(&env, &id).set_admin(&stranger);

    assert_eq!(RegistryClient::new(&env, &id).admin(), Some(stranger));
}

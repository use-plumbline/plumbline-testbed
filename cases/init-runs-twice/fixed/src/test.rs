use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn a_second_initialize_is_refused() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let client = RegistryClient::new(&env, &env.register(Registry, ()));
    client.initialize(&admin);

    assert_eq!(
        client.try_initialize(&Address::generate(&env)),
        Err(Ok(Error::AlreadyInitialized))
    );
    assert_eq!(client.admin(), Some(admin));
}

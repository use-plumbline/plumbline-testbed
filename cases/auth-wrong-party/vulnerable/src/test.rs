use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn a_stranger_authorizes_as_themselves_and_takes_over() {
    let env = Env::default();
    env.mock_all_auths();
    let stranger = Address::generate(&env);
    let id = env.register(Registry, (Address::generate(&env),));
    let client = RegistryClient::new(&env, &id);

    client.set_admin(&stranger, &stranger);

    // The only signature the call needed was the stranger's own.
    assert_eq!(env.auths().len(), 1);
    assert_eq!(env.auths()[0].0, stranger);
    assert_eq!(client.admin(), Some(stranger));
}

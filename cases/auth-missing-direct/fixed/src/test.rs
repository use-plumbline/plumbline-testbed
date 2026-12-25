use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn a_stranger_cannot_replace_the_admin() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let id = env.register(Registry, (admin.clone(),));
    let client = RegistryClient::new(&env, &id);

    assert!(client.try_set_admin(&Address::generate(&env)).is_err());
    assert_eq!(client.admin(), Some(admin));
}

#[test]
fn the_admin_can() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let next = Address::generate(&env);
    let id = env.register(Registry, (admin.clone(),));
    let client = RegistryClient::new(&env, &id);

    client.set_admin(&next);

    assert_eq!(env.auths()[0].0, admin);
    assert_eq!(client.admin(), Some(next));
}

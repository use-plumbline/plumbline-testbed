use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn only_the_admin_can_set_the_limit() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let client = LimitsClient::new(&env, &env.register(Limits, (&admin,)));
    assert!(client.try_set_limit(&5).is_err());
    assert_eq!(client.limit(), None);

    env.mock_all_auths();
    client.set_limit(&5);
    assert_eq!(env.auths()[0].0, admin);
    assert_eq!(client.limit(), Some(5));
}

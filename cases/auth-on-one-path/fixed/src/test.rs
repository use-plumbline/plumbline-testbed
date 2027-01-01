use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn only_the_admin_can_change_the_fee() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let client = FeesClient::new(&env, &env.register(Fees, (&admin,)));
    assert!(client.try_set_fee(&31).is_err());
    assert!(client.try_set_fee(&0).is_err());
    assert_eq!(client.fee(), 30);

    env.mock_all_auths();
    client.set_fee(&0);
    assert_eq!(env.auths()[0].0, admin);
    assert_eq!(client.fee(), 0);
}

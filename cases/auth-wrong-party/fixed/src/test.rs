use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn only_the_admin_can_hand_over() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, stranger) = (Address::generate(&env), Address::generate(&env));
    let id = env.register(Registry, (admin.clone(),));
    let client = RegistryClient::new(&env, &id);

    assert_eq!(
        client.try_set_admin(&stranger, &stranger),
        Err(Ok(Error::NotAdmin))
    );
    client.set_admin(&admin, &stranger);
    assert_eq!(client.admin(), Some(stranger));
}

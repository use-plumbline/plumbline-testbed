use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn a_stranger_sets_the_fee_to_zero() {
    let env = Env::default();
    let client = FeesClient::new(&env, &env.register(Fees, (Address::generate(&env),)));
    assert!(client.try_set_fee(&31).is_err());

    // Nobody signs anything.
    client.set_fee(&0);

    assert_eq!(client.fee(), 0);
}

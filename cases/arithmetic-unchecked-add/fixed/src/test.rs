use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn a_huge_pledge_is_refused_and_blocks_nobody() {
    let env = Env::default();
    env.mock_all_auths();
    let who = Address::generate(&env);
    let client = PledgesClient::new(&env, &env.register(Pledges, ()));

    for amount in [i128::MAX, MAX_PLEDGE + 1, 0, -1] {
        assert_eq!(
            client.try_pledge(&who, &amount),
            Err(Ok(Error::InvalidAmount))
        );
    }
    assert_eq!(client.pledge(&who, &MAX_PLEDGE), MAX_PLEDGE);
    assert_eq!(client.pledge(&who, &1), MAX_PLEDGE + 1);
}

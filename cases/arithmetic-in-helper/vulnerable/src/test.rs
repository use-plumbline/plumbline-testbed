use super::*;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::xdr::ScErrorType;

#[test]
fn one_huge_pledge_blocks_everyone_after_it() {
    let env = Env::default();
    env.mock_all_auths();
    let client = PledgesClient::new(&env, &env.register(Pledges, ()));
    client.pledge(&Address::generate(&env), &i128::MAX);

    let Err(Ok(error)) = client.try_pledge(&Address::generate(&env), &1) else {
        panic!("the pledge went through");
    };
    // The host's own error, so a caller cannot tell what went wrong.
    assert!(!error.is_type(ScErrorType::Contract));
}

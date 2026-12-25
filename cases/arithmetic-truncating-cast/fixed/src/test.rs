use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn amounts_that_do_not_fit_are_refused() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(Vault, ());
    let client = VaultClient::new(&env, &id);
    let from = Address::generate(&env);

    for amount in [(1 << 64) + 5, -1] {
        assert_eq!(
            client.try_deposit(&from, &amount),
            Err(Ok(Error::InvalidAmount))
        );
    }
    assert_eq!(client.deposit(&from, &7), 7);
    assert_eq!(
        client.try_deposit(&from, &(u64::MAX as i128)),
        Err(Ok(Error::Overflow))
    );
}

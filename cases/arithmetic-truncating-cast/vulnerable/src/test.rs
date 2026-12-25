use super::*;
use soroban_sdk::testutils::Address as _;

fn deposit(amount: i128) -> u64 {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(Vault, ());
    VaultClient::new(&env, &id).deposit(&Address::generate(&env), &amount)
}

#[test]
fn a_large_deposit_is_credited_as_almost_nothing() {
    assert_eq!(deposit((1 << 64) + 5), 5);
}

#[test]
fn a_negative_deposit_is_credited_as_a_fortune() {
    assert_eq!(deposit(-1), u64::MAX);
}

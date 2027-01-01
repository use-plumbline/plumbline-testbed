use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn a_stranger_claims_the_prize_first() {
    let env = Env::default();
    let (winner, stranger) = (Address::generate(&env), Address::generate(&env));
    let client = PrizesClient::new(&env, &env.register(Prizes, (&winner,)));

    // Nobody signs anything.
    client.claim(&1, &stranger);

    assert_eq!(client.paid_to(&1), Some(stranger));
    assert_eq!(
        client.try_claim(&1, &winner),
        Err(Ok(Error::AlreadyClaimed))
    );
}

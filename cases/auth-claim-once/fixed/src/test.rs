use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn only_the_winner_can_claim_and_only_once() {
    let env = Env::default();
    let (winner, stranger) = (Address::generate(&env), Address::generate(&env));
    let client = PrizesClient::new(&env, &env.register(Prizes, (&winner,)));

    assert!(client.try_claim(&1, &stranger).is_err());
    assert_eq!(client.paid_to(&1), None);

    env.mock_all_auths();
    client.claim(&1, &winner);
    assert_eq!(env.auths()[0].0, winner);
    assert_eq!(client.paid_to(&1), Some(winner.clone()));
    assert_eq!(
        client.try_claim(&1, &winner),
        Err(Ok(Error::AlreadyClaimed))
    );
}

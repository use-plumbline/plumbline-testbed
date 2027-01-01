use super::*;
use soroban_sdk::testutils::{storage::Persistent as _, Address as _, Ledger as _};

/// The lifetimes of a player's name and score, just after both are written.
fn ttls(env: &Env) -> (u32, u32) {
    env.mock_all_auths();
    env.ledger().with_mut(|l| {
        l.min_persistent_entry_ttl = 100;
        l.max_entry_ttl = 1_000_000;
    });
    let who = Address::generate(env);
    let id = env.register(Players, ());
    PlayersClient::new(env, &id).set_name(&who, &7);
    PlayersClient::new(env, &id).set_score(&who, &9);
    env.as_contract(&id, || {
        let store = env.storage().persistent();
        (
            store.get_ttl(&DataKey::Name(who.clone())),
            store.get_ttl(&DataKey::Score(who)),
        )
    })
}

#[test]
fn both_entries_live_for_a_month() {
    assert_eq!(ttls(&Env::default()), (MONTH, MONTH));
}

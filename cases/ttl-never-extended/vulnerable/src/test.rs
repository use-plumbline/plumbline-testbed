use super::*;
use soroban_sdk::testutils::{storage::Persistent as _, Address as _, Ledger as _};

fn ttl_after_writing(env: &Env) -> u32 {
    env.mock_all_auths();
    env.ledger().with_mut(|l| {
        l.min_persistent_entry_ttl = 100;
        l.max_entry_ttl = 1_000_000;
    });
    let who = Address::generate(env);
    let id = env.register(Notes, ());
    NotesClient::new(env, &id).write(&who, &7);
    env.as_contract(&id, || {
        env.storage().persistent().get_ttl(&DataKey::Note(who))
    })
}

#[test]
fn an_entry_gets_only_the_network_minimum() {
    let env = Env::default();
    // 100 ledgers, the minimum set above, less the one it was written in.
    assert_eq!(ttl_after_writing(&env), 99);
}

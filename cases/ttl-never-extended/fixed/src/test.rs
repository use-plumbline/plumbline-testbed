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
fn an_entry_lives_for_a_month() {
    let env = Env::default();
    assert_eq!(ttl_after_writing(&env), MONTH);
}

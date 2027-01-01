#![no_std]
use soroban_sdk::{contract, contractimpl, contractmeta, contracttype, Address, Env};

contractmeta!(
    key = "Description",
    val = "Testbed case, not for deployment"
);

/// Ledgers in 30 days, at one every five seconds.
const MONTH: u32 = 518_400;

#[contracttype]
pub enum DataKey {
    Name(Address),
    Score(Address),
}

#[contract]
pub struct Players;

#[contractimpl]
impl Players {
    pub fn set_name(env: Env, who: Address, name: u32) {
        who.require_auth();
        let key = DataKey::Name(who);
        env.storage().persistent().set(&key, &name);
        env.storage().persistent().extend_ttl(&key, MONTH, MONTH);
    }

    pub fn set_score(env: Env, who: Address, score: u32) {
        who.require_auth();
        let key = DataKey::Score(who);
        env.storage().persistent().set(&key, &score);
        env.storage().persistent().extend_ttl(&key, MONTH, MONTH);
    }
}

#[cfg(test)]
mod test;

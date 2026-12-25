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
    Note(Address),
}

#[contract]
pub struct Notes;

#[contractimpl]
impl Notes {
    pub fn write(env: Env, who: Address, value: u32) {
        who.require_auth();
        let key = DataKey::Note(who);
        env.storage().persistent().set(&key, &value);
        env.storage().persistent().extend_ttl(&key, MONTH, MONTH);
    }
}

#[cfg(test)]
mod test;

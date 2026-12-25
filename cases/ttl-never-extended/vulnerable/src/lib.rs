#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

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
        env.storage().persistent().set(&DataKey::Note(who), &value);
    }
}

#[cfg(test)]
mod test;

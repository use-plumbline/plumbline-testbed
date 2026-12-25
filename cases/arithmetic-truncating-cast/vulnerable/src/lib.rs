#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
pub enum DataKey {
    Balance(Address),
}

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    /// Records a deposit and returns the new balance.
    pub fn deposit(env: Env, from: Address, amount: i128) -> u64 {
        from.require_auth();
        let key = DataKey::Balance(from);
        let balance: u64 = env.storage().instance().get(&key).unwrap_or(0);
        let updated = balance.saturating_add(amount as u64);
        env.storage().instance().set(&key, &updated);
        updated
    }
}

#[cfg(test)]
mod test;

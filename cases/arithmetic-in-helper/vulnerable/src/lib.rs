#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
pub enum DataKey {
    Total,
}

#[contract]
pub struct Pledges;

#[contractimpl]
impl Pledges {
    /// Counts a promise to pay. Returns the new total.
    pub fn pledge(env: Env, from: Address, amount: i128) -> i128 {
        from.require_auth();
        let total: i128 = env.storage().instance().get(&DataKey::Total).unwrap_or(0);
        let updated = add(total, amount);
        env.storage().instance().set(&DataKey::Total, &updated);
        updated
    }
}

fn add(total: i128, amount: i128) -> i128 {
    total + amount
}

#[cfg(test)]
mod test;

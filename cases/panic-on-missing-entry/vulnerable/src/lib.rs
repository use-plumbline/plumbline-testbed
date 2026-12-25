#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol};

#[contracttype]
pub enum DataKey {
    Price(Symbol),
}

#[contract]
pub struct Prices;

#[contractimpl]
impl Prices {
    pub fn price(env: Env, item: Symbol) -> u32 {
        env.storage().instance().get(&DataKey::Price(item)).unwrap()
    }
}

#[cfg(test)]
mod test;

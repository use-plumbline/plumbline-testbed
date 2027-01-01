#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol};

#[contracttype]
pub enum DataKey {
    Stock(Symbol),
}

#[contract]
pub struct Shop;

#[contractimpl]
impl Shop {
    pub fn in_stock(env: Env, item: Symbol) -> bool {
        stock(&env, item) > 0
    }
}

fn stock(env: &Env, item: Symbol) -> u32 {
    env.storage().instance().get(&DataKey::Stock(item)).unwrap()
}

#[cfg(test)]
mod test;

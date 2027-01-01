#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contractmeta, contracttype, Env, Symbol};

contractmeta!(
    key = "Description",
    val = "Testbed case, not for deployment"
);

#[contracttype]
pub enum DataKey {
    Stock(Symbol),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    UnknownItem = 1,
}

#[contract]
pub struct Shop;

#[contractimpl]
impl Shop {
    pub fn in_stock(env: Env, item: Symbol) -> Result<bool, Error> {
        Ok(stock(&env, item)? > 0)
    }
}

fn stock(env: &Env, item: Symbol) -> Result<u32, Error> {
    env.storage()
        .instance()
        .get(&DataKey::Stock(item))
        .ok_or(Error::UnknownItem)
}

#[cfg(test)]
mod test;

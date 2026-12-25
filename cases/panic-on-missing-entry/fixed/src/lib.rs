#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contractmeta, contracttype, Env, Symbol};

contractmeta!(
    key = "Description",
    val = "Testbed case, not for deployment"
);

#[contracttype]
pub enum DataKey {
    Price(Symbol),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    UnknownItem = 1,
}

#[contract]
pub struct Prices;

#[contractimpl]
impl Prices {
    pub fn price(env: Env, item: Symbol) -> Result<u32, Error> {
        env.storage()
            .instance()
            .get(&DataKey::Price(item))
            .ok_or(Error::UnknownItem)
    }
}

#[cfg(test)]
mod test;

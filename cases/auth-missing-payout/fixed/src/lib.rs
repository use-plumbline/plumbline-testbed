#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contractmeta, contracttype, token, Address, Env,
};

contractmeta!(
    key = "Description",
    val = "Testbed case, not for deployment"
);

#[contracttype]
pub enum DataKey {
    Owner,
    Token,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    NotInitialized = 1,
}

#[contract]
pub struct Treasury;

#[contractimpl]
impl Treasury {
    pub fn __constructor(env: Env, owner: Address, token: Address) {
        env.storage().instance().set(&DataKey::Owner, &owner);
        env.storage().instance().set(&DataKey::Token, &token);
    }

    pub fn pay(env: Env, to: Address, amount: i128) -> Result<(), Error> {
        let store = env.storage().instance();
        let owner: Address = store.get(&DataKey::Owner).ok_or(Error::NotInitialized)?;
        owner.require_auth();
        let token = store.get(&DataKey::Token).ok_or(Error::NotInitialized)?;
        token::TokenClient::new(&env, &token).transfer(
            &env.current_contract_address(),
            &to,
            &amount,
        );
        Ok(())
    }
}

#[cfg(test)]
mod test;

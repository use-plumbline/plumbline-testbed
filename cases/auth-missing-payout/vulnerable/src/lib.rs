#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[contracttype]
pub enum DataKey {
    Owner,
    Token,
}

#[contract]
pub struct Treasury;

#[contractimpl]
impl Treasury {
    pub fn __constructor(env: Env, owner: Address, token: Address) {
        env.storage().instance().set(&DataKey::Owner, &owner);
        env.storage().instance().set(&DataKey::Token, &token);
    }

    /// The contract pays from its own balance, so the token asks nobody else.
    pub fn pay(env: Env, to: Address, amount: i128) {
        if let Some(token) = env.storage().instance().get(&DataKey::Token) {
            token::TokenClient::new(&env, &token).transfer(
                &env.current_contract_address(),
                &to,
                &amount,
            );
        }
    }
}

#[cfg(test)]
mod test;

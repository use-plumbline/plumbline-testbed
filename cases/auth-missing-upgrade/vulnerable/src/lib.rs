#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, BytesN, ContractExecutable, Env};

#[contracttype]
pub enum DataKey {
    Admin,
}

#[contract]
pub struct Upgradable;

#[contractimpl]
impl Upgradable {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    pub fn admin(env: Env) -> Option<Address> {
        env.storage().instance().get(&DataKey::Admin)
    }

    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) {
        env.deployer()
            .update_current_contract(ContractExecutable::Wasm(new_wasm_hash));
    }
}

#[cfg(test)]
mod test;

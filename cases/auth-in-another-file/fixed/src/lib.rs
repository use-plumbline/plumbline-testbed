#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contractmeta, contracttype, Address, Env,
};

contractmeta!(
    key = "Description",
    val = "Testbed case, not for deployment"
);

#[contracttype]
pub enum DataKey {
    Admin,
    Limit,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    NotInitialized = 1,
}

#[contract]
pub struct Limits;

#[contractimpl]
impl Limits {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    pub fn limit(env: Env) -> Option<u32> {
        env.storage().instance().get(&DataKey::Limit)
    }

    pub fn set_limit(env: Env, limit: u32) -> Result<(), Error> {
        require_admin(&env)?;
        env.storage().instance().set(&DataKey::Limit, &limit);
        Ok(())
    }
}

fn require_admin(env: &Env) -> Result<(), Error> {
    let admin: Address = env
        .storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(Error::NotInitialized)?;
    admin.require_auth();
    Ok(())
}

#[cfg(test)]
mod test;

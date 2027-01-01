#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env};

#[contracttype]
pub enum DataKey {
    Admin,
    Fee,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    NotInitialized = 1,
}

#[contract]
pub struct Fees;

#[contractimpl]
impl Fees {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Fee, &30_u32);
    }

    pub fn fee(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::Fee).unwrap_or(0)
    }

    /// Raising the fee needs the admin. Lowering it was thought to be harmless.
    pub fn set_fee(env: Env, fee: u32) -> Result<(), Error> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(Error::NotInitialized)?;
        if fee > Self::fee(env.clone()) {
            admin.require_auth();
        }
        env.storage().instance().set(&DataKey::Fee, &fee);
        Ok(())
    }
}

#[cfg(test)]
mod test;

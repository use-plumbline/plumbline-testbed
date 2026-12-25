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
    Balance(Address),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    InvalidAmount = 1,
    Overflow = 2,
}

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    /// Records a deposit and returns the new balance.
    pub fn deposit(env: Env, from: Address, amount: i128) -> Result<u64, Error> {
        from.require_auth();
        let amount = u64::try_from(amount).map_err(|_| Error::InvalidAmount)?;
        let key = DataKey::Balance(from);
        let balance: u64 = env.storage().instance().get(&key).unwrap_or(0);
        let updated = balance.checked_add(amount).ok_or(Error::Overflow)?;
        env.storage().instance().set(&key, &updated);
        Ok(updated)
    }
}

#[cfg(test)]
mod test;

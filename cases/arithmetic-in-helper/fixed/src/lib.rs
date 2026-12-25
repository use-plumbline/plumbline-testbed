#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contractmeta, contracttype, Address, Env,
};

contractmeta!(
    key = "Description",
    val = "Testbed case, not for deployment"
);

/// Far above any real pledge, and far below what could fill the total.
const MAX_PLEDGE: i128 = 1 << 100;

#[contracttype]
pub enum DataKey {
    Total,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    InvalidAmount = 1,
    Overflow = 2,
}

#[contract]
pub struct Pledges;

#[contractimpl]
impl Pledges {
    /// Counts a promise to pay. Returns the new total.
    pub fn pledge(env: Env, from: Address, amount: i128) -> Result<i128, Error> {
        from.require_auth();
        if !(1..=MAX_PLEDGE).contains(&amount) {
            return Err(Error::InvalidAmount);
        }
        let total: i128 = env.storage().instance().get(&DataKey::Total).unwrap_or(0);
        let updated = add(total, amount)?;
        env.storage().instance().set(&DataKey::Total, &updated);
        Ok(updated)
    }
}

fn add(total: i128, amount: i128) -> Result<i128, Error> {
    total.checked_add(amount).ok_or(Error::Overflow)
}

#[cfg(test)]
mod test;

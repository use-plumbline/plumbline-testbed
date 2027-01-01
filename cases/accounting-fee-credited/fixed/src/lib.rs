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
    Token,
    Collector,
    Balance(Address),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    NotInitialized = 1,
    InvalidAmount = 2,
    Overflow = 3,
}

#[contract]
pub struct Savings;

#[contractimpl]
impl Savings {
    pub fn __constructor(env: Env, token: Address, collector: Address) {
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage()
            .instance()
            .set(&DataKey::Collector, &collector);
    }

    pub fn balance(env: Env, who: Address) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::Balance(who))
            .unwrap_or(0)
    }

    /// Takes `amount` from the saver. One percent of it goes to the collector.
    pub fn deposit(env: Env, from: Address, amount: i128) -> Result<(), Error> {
        from.require_auth();
        if amount < 100 {
            return Err(Error::InvalidAmount);
        }
        let fee = amount.checked_div(100).ok_or(Error::Overflow)?;
        let credit = amount.checked_sub(fee).ok_or(Error::Overflow)?;
        let updated = Self::balance(env.clone(), from.clone())
            .checked_add(credit)
            .ok_or(Error::Overflow)?;
        env.storage()
            .instance()
            .set(&DataKey::Balance(from.clone()), &updated);
        let (token, collector) = Self::parties(&env)?;
        let token = token::TokenClient::new(&env, &token);
        token.transfer(&from, env.current_contract_address(), &amount);
        token.transfer(&env.current_contract_address(), &collector, &fee);
        Ok(())
    }

    pub fn withdraw(env: Env, from: Address) -> Result<(), Error> {
        from.require_auth();
        let held = Self::balance(env.clone(), from.clone());
        env.storage()
            .instance()
            .remove(&DataKey::Balance(from.clone()));
        let (token, _) = Self::parties(&env)?;
        token::TokenClient::new(&env, &token).transfer(
            &env.current_contract_address(),
            &from,
            &held,
        );
        Ok(())
    }

    fn parties(env: &Env) -> Result<(Address, Address), Error> {
        let store = env.storage().instance();
        let token = store.get(&DataKey::Token).ok_or(Error::NotInitialized)?;
        let collector = store
            .get(&DataKey::Collector)
            .ok_or(Error::NotInitialized)?;
        Ok((token, collector))
    }
}

#[cfg(test)]
mod test;

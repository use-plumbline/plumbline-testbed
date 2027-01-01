#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env};

#[contracttype]
pub enum DataKey {
    Winner(u32),
    Claimed(u32),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    AlreadyClaimed = 1,
    NoSuchRound = 2,
}

#[contract]
pub struct Prizes;

#[contractimpl]
impl Prizes {
    pub fn __constructor(env: Env, first_winner: Address) {
        env.storage()
            .instance()
            .set(&DataKey::Winner(1), &first_winner);
    }

    /// Records who receives the prize of `round`. The winner may name somebody else.
    pub fn claim(env: Env, round: u32, to: Address) -> Result<(), Error> {
        if env.storage().instance().has(&DataKey::Claimed(round)) {
            return Err(Error::AlreadyClaimed);
        }
        if !env.storage().instance().has(&DataKey::Winner(round)) {
            return Err(Error::NoSuchRound);
        }
        env.storage().instance().set(&DataKey::Claimed(round), &to);
        Ok(())
    }

    pub fn paid_to(env: Env, round: u32) -> Option<Address> {
        env.storage().instance().get(&DataKey::Claimed(round))
    }
}

#[cfg(test)]
mod test;

#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env, String,
};

const DAY: u32 = 17_280;

#[contracttype]
pub enum DataKey {
    Admin,
    Balance(Address),
    TotalSupply,
    Name,
    Symbol,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    NotAdmin = 3,
    InvalidAmount = 4,
    InsufficientBalance = 5,
}

#[contract]
pub struct CampusCoin;

#[contractimpl]
impl CampusCoin {
    /// Initialize the campus token once.
    pub fn initialize(env: Env, admin: Address, name: String, symbol: String) -> Result<(), Error> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(Error::AlreadyInitialized);
        }

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Name, &name);
        env.storage().instance().set(&DataKey::Symbol, &symbol);
        env.storage().instance().set(&DataKey::TotalSupply, &0_i128);
        env.storage().instance().extend_ttl(6 * DAY, 7 * DAY);

        env.events().publish((symbol_short!("init"), admin), symbol);
        Ok(())
    }

    /// Admin grants Campus Coin to a student.
    pub fn mint(env: Env, to: Address, amount: i128) -> Result<(), Error> {
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        let admin: Address = Self::admin(env.clone())?;
        admin.require_auth();

        let current = Self::balance(env.clone(), to.clone());
        let new_balance = current + amount;
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &new_balance);
        env.storage()
            .persistent()
            .extend_ttl(&DataKey::Balance(to.clone()), 29 * DAY, 30 * DAY);

        let supply = Self::total_supply(env.clone());
        env.storage()
            .instance()
            .set(&DataKey::TotalSupply, &(supply + amount));
        env.storage().instance().extend_ttl(6 * DAY, 7 * DAY);

        env.events().publish((symbol_short!("mint"), to), amount);
        Ok(())
    }

    /// Student transfers Campus Coin to another wallet.
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) -> Result<(), Error> {
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        from.require_auth();

        let from_balance = Self::balance(env.clone(), from.clone());
        if from_balance < amount {
            return Err(Error::InsufficientBalance);
        }

        let to_balance = Self::balance(env.clone(), to.clone());
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(from_balance - amount));
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &(to_balance + amount));

        env.storage()
            .persistent()
            .extend_ttl(&DataKey::Balance(from.clone()), 29 * DAY, 30 * DAY);
        env.storage()
            .persistent()
            .extend_ttl(&DataKey::Balance(to.clone()), 29 * DAY, 30 * DAY);

        env.events()
            .publish((symbol_short!("send"), from, to), amount);
        Ok(())
    }

    /// Student burns points to redeem a real-world reward.
    /// Example: exchange 50 CAMP for a canteen voucher.
    pub fn redeem(env: Env, student: Address, amount: i128, reward: String) -> Result<(), Error> {
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        student.require_auth();

        let balance = Self::balance(env.clone(), student.clone());
        if balance < amount {
            return Err(Error::InsufficientBalance);
        }

        env.storage()
            .persistent()
            .set(&DataKey::Balance(student.clone()), &(balance - amount));
        env.storage()
            .persistent()
            .extend_ttl(&DataKey::Balance(student.clone()), 29 * DAY, 30 * DAY);

        let supply = Self::total_supply(env.clone());
        env.storage()
            .instance()
            .set(&DataKey::TotalSupply, &(supply - amount));
        env.storage().instance().extend_ttl(6 * DAY, 7 * DAY);

        env.events()
            .publish((symbol_short!("redeem"), student, reward), amount);
        Ok(())
    }

    pub fn balance(env: Env, owner: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(owner))
            .unwrap_or(0)
    }

    pub fn admin(env: Env) -> Result<Address, Error> {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(Error::NotInitialized)
    }

    pub fn name(env: Env) -> String {
        env.storage().instance().get(&DataKey::Name).unwrap()
    }

    pub fn symbol(env: Env) -> String {
        env.storage().instance().get(&DataKey::Symbol).unwrap()
    }

    pub fn total_supply(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::TotalSupply)
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env, String};

    #[test]
    fn test_campus_coin_flow() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(CampusCoin, ());
        let client = CampusCoinClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let alice = Address::generate(&env);
        let bob = Address::generate(&env);

        client.initialize(
            &admin,
            &String::from_str(&env, "Campus Coin"),
            &String::from_str(&env, "CAMP"),
        );

        client.mint(&alice, &1_000);
        assert_eq!(client.balance(&alice), 1_000);
        assert_eq!(client.total_supply(), 1_000);

        client.transfer(&alice, &bob, &250);
        assert_eq!(client.balance(&alice), 750);
        assert_eq!(client.balance(&bob), 250);

        client.redeem(&bob, &100, &String::from_str(&env, "Canteen Voucher"));
        assert_eq!(client.balance(&bob), 150);
        assert_eq!(client.total_supply(), 900);
    }
}

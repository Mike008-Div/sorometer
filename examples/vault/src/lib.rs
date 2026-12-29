#![no_std]
//! Holds deposits of one Stellar Asset Contract token. Every deposit and
//! withdrawal is a cross-contract call into the token, which instantiates a
//! second contract and is where costs grow fastest.

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    /// Amounts must be positive.
    InvalidAmount = 1,
    /// The withdrawal is more than the account has in the vault.
    InsufficientBalance = 2,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Token,
    /// What an account has deposited and not yet withdrawn.
    Balance(Address),
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Deposited {
    #[topic]
    pub from: Address,
    pub amount: i128,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Withdrawn {
    #[topic]
    pub to: Address,
    pub amount: i128,
}

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    /// Sets the token the vault holds. It can't be changed afterwards.
    pub fn __constructor(env: Env, token: Address) {
        env.storage().instance().set(&DataKey::Token, &token);
    }

    /// Moves `amount` of the token from `from` into the vault and returns
    /// `from`'s new balance in the vault.
    pub fn deposit(env: Env, from: Address, amount: i128) -> Result<i128, Error> {
        from.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let vault = env.current_contract_address();
        token::Client::new(&env, &Self::token(env.clone())).transfer(&from, &vault, &amount);
        let balance = Self::balance(env.clone(), from.clone()) + amount;
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &balance);
        Deposited { from, amount }.publish(&env);
        Ok(balance)
    }

    /// Sends `amount` of the token from the vault back to `to` and returns
    /// `to`'s remaining balance in the vault.
    pub fn withdraw(env: Env, to: Address, amount: i128) -> Result<i128, Error> {
        to.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let balance = Self::balance(env.clone(), to.clone());
        if amount > balance {
            return Err(Error::InsufficientBalance);
        }
        let remaining = balance - amount;
        let key = DataKey::Balance(to.clone());
        if remaining == 0 {
            env.storage().persistent().remove(&key);
        } else {
            env.storage().persistent().set(&key, &remaining);
        }
        let vault = env.current_contract_address();
        token::Client::new(&env, &Self::token(env.clone())).transfer(&vault, &to, &amount);
        Withdrawn { to, amount }.publish(&env);
        Ok(remaining)
    }

    /// What `of` has deposited and not yet withdrawn.
    pub fn balance(env: Env, of: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(of))
            .unwrap_or(0)
    }

    /// The token this vault holds.
    pub fn token(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Token)
            .expect("set by the constructor")
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{
        testutils::Address as _,
        token::{StellarAssetClient, TokenClient},
    };

    /// A vault over a fresh Stellar Asset Contract, with `minted` given to a
    /// new account.
    fn setup(env: &Env, minted: i128) -> (VaultClient<'_>, TokenClient<'_>, Address) {
        env.mock_all_auths();
        let admin = Address::generate(env);
        let sac = env.register_stellar_asset_contract_v2(admin);
        let user = Address::generate(env);
        StellarAssetClient::new(env, &sac.address()).mint(&user, &minted);
        let vault = VaultClient::new(env, &env.register(Vault, (sac.address(),)));
        (vault, TokenClient::new(env, &sac.address()), user)
    }

    #[test]
    fn deposits_and_withdraws() {
        let env = Env::default();
        let (vault, token, user) = setup(&env, 1_000);
        assert_eq!(vault.token(), token.address);

        assert_eq!(vault.deposit(&user, &600), 600);
        assert_eq!(vault.deposit(&user, &100), 700);
        assert_eq!(token.balance(&user), 300);
        assert_eq!(token.balance(&vault.address), 700);

        assert_eq!(vault.withdraw(&user, &500), 200);
        assert_eq!(vault.balance(&user), 200);
        assert_eq!(token.balance(&user), 800);

        assert_eq!(vault.withdraw(&user, &200), 0);
        assert_eq!(token.balance(&vault.address), 0);
        assert_eq!(token.balance(&user), 1_000);
    }

    #[test]
    fn refuses_overdrafts_and_non_positive_amounts() {
        let env = Env::default();
        let (vault, token, user) = setup(&env, 1_000);
        vault.deposit(&user, &100);

        assert_eq!(
            vault.try_withdraw(&user, &101),
            Err(Ok(Error::InsufficientBalance))
        );
        assert_eq!(vault.try_deposit(&user, &0), Err(Ok(Error::InvalidAmount)));
        assert_eq!(
            vault.try_withdraw(&user, &-1),
            Err(Ok(Error::InvalidAmount))
        );
        // Nothing moved.
        assert_eq!(vault.balance(&user), 100);
        assert_eq!(token.balance(&user), 900);
    }

    #[test]
    fn balances_are_per_account() {
        let env = Env::default();
        let (vault, _, alice) = setup(&env, 1_000);
        let bob = Address::generate(&env);
        vault.deposit(&alice, &250);
        assert_eq!(vault.balance(&bob), 0);
        assert_eq!(
            vault.try_withdraw(&bob, &1),
            Err(Ok(Error::InsufficientBalance))
        );
    }
}

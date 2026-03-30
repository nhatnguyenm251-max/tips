#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[contracttype]
pub enum DataKey {
    Admin,
}

#[contract]
pub struct TipContract;

#[contractimpl]
impl TipContract {
    /// Initialize the contract with the admin/creator address.
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Tip the creator using a specific token.
    pub fn tip(env: Env, from: Address, token: Address, amount: i128) {
        // Ensure the sender has authorized this transaction
        from.require_auth();

        // Get the creator's address
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();

        // Transfer the tokens from the sender to the creator
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&from, &admin, &amount);

        // Optionally emit an event
        env.events().publish((soroban_sdk::symbol_short!("tip"), from, token), amount);
    }
}

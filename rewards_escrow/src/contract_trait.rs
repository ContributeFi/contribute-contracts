use soroban_sdk::{Address, BytesN, Env, String, Vec};

use crate::{data::QuestRewardDetails, errors::ContractError};

pub trait ContributeTrait {
    // -------------------------------------------------------------------------
    // Constructor
    // -------------------------------------------------------------------------
    fn __constructor(
        e: Env,
        admin: Address,
        winner_authority: Address,
        protocol_treasury: Address,
        base_fee: i128,
    ) -> Result<(), ContractError>;

    // -------------------------------------------------------------------------
    // Admin Management
    // -------------------------------------------------------------------------
    fn get_admin(e: Env) -> Option<Address>;
    fn set_admin(e: Env, new_admin: Address) -> Result<(), ContractError>;

    // -------------------------------------------------------------------------
    // Base Fee Configuration
    // -------------------------------------------------------------------------
    fn set_base_fee(e: Env, fee: i128) -> Result<(), ContractError>;
    fn get_base_fee(e: Env) -> Option<i128>;

    // -------------------------------------------------------------------------
    // Supported Fee Assets
    // -------------------------------------------------------------------------
    fn add_supported_fee_asset(e: Env, asset: Address, rate: i128) -> Result<(), ContractError>;
    fn remove_supported_fee_asset(e: Env, asset: Address) -> Result<(), ContractError>;
    fn deposit_reward_escrow(
        e: Env,
        quest_id: String,
        creator_id: String,
        platform: String,
        from: Address,
        reward_asset: Address,
        total: i128,
        reward_amounts: Vec<i128>,
        fee_asset: Address,
        starts_at: u64,
        ends_at: u64,
    ) -> Result<BytesN<32>, ContractError>;
    fn commit_winners(e: Env, quest_id: String, winners: Vec<String>) -> Result<(), ContractError>;
    fn get_quest_reward(e: Env, reward_id: BytesN<32>) -> Option<QuestRewardDetails>;
    fn get_quest_payment(e: Env, quest_id: String) -> Option<BytesN<32>>;

    fn set_fee_asset_rate(e: Env, asset: Address, rate: i128) -> Result<(), ContractError>;

    fn get_is_supported_fee_asset(e: Env, asset: Address) -> bool;
    fn get_supported_fee_assets(e: Env) -> Vec<Address>;
    fn get_fee_asset_rate(e: Env, asset: Address) -> Result<i128, ContractError>;

    // -------------------------------------------------------------------------
    // Fee Logic (Core)
    // -------------------------------------------------------------------------
    // Determines whether to collect fee immediately or defer
    fn get_fee(e: Env, asset: Address) -> Result<i128, ContractError>;

    // -------------------------------------------------------------------------
    // Contract Upgrade
    // -------------------------------------------------------------------------
    fn upgrade(e: Env, new_wasm_hash: BytesN<32>);
}

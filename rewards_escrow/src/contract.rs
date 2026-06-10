use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, String, Vec};

use crate::contract_trait::ContributeTrait;
use crate::data::{QuestRewardDetails, QuestRewardStatus, WinnerDetails};
use crate::errors::ContractError;
use crate::fees::{
    delete_fee_asset_rate, read_actual_fee, read_base_fee, read_fee_asset_rate, write_base_fee,
    write_fee_asset_rate,
};
use crate::platform::validate_platform;
use crate::quest_rewards::{
    generate_reward_id, increase_nonce, now, read_nonce, read_quest_payment, read_quest_reward,
    read_quest_winners, sum_amounts, write_quest_payment, write_quest_reward, write_quest_winners,
};

use contribute_access::{
    authenticate_admin, read_admin, read_protocol_treasury, read_winner_authority, write_admin,
    write_protocol_treasury, write_winner_authority,
};
use contribute_shared::tokens::{
    read_is_supported_asset, read_supported_assets, send_asset, take_asset, write_add_asset,
    write_remove_asset,
};

#[contract]
pub struct Contribute;

#[contractimpl]
impl ContributeTrait for Contribute {
    fn __constructor(
        e: Env,
        admin: Address,
        winner_authority: Address,
        protocol_treasury: Address,
        base_fee: i128,
    ) -> Result<(), ContractError> {
        if base_fee <= 0 {
            return Err(ContractError::InvalidAmount);
        }

        write_admin(&e, &admin);
        write_winner_authority(&e, &winner_authority);
        write_protocol_treasury(&e, &protocol_treasury);
        write_base_fee(&e, base_fee);

        Ok(())
    }

    // -------------------------------------------------------------------------
    // Admin Management
    // -------------------------------------------------------------------------
    fn set_admin(e: Env, new_admin: Address) -> Result<(), ContractError> {
        authenticate_admin(&e);
        write_admin(&e, &new_admin);
        Ok(())
    }

    fn get_admin(e: Env) -> Option<Address> {
        read_admin(&e)
    }

    // -------------------------------------------------------------------------
    // Base Fee Configuration
    // -------------------------------------------------------------------------
    fn set_base_fee(e: Env, fee: i128) -> Result<(), ContractError> {
        authenticate_admin(&e);

        if fee <= 0 {
            return Err(ContractError::InvalidAmount);
        }

        write_base_fee(&e, fee);
        Ok(())
    }

    fn get_base_fee(e: Env) -> Option<i128> {
        read_base_fee(&e)
    }

    // -------------------------------------------------------------------------
    // Supported Fee Assets
    // -------------------------------------------------------------------------
    // Adds an asset as a supported fee payment asset and stores its conversion rate.
    fn add_supported_fee_asset(e: Env, asset: Address, rate: i128) -> Result<(), ContractError> {
        authenticate_admin(&e);

        if rate <= 0 {
            return Err(ContractError::InvalidAmount);
        }

        write_add_asset(&e, asset.clone());
        write_fee_asset_rate(&e, &asset, rate);

        Ok(())
    }

    // Removes an asset from the supported fee asset list and deletes its rate.
    fn remove_supported_fee_asset(e: Env, asset: Address) -> Result<(), ContractError> {
        authenticate_admin(&e);
        write_remove_asset(&e, asset.clone());
        delete_fee_asset_rate(&e, &asset);
        Ok(())
    }

    // Updates the conversion rate for a supported fee asset.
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
    ) -> Result<BytesN<32>, ContractError> {
        from.require_auth();
        validate_platform(&platform)?;

        let created_at = now(&e);

        if starts_at >= ends_at || ends_at <= created_at {
            return Err(ContractError::InvalidTimeRange);
        }
        let sum = sum_amounts(reward_amounts.clone())?;

        if total <= 0 || total != sum {
            return Err(ContractError::InvalidAmount);
        }

        let reward_id = generate_reward_id(
            &e,
            quest_id.clone(),
            creator_id.clone(),
            platform.clone(),
            reward_asset.clone(),
            total,
            reward_amounts.clone(),
            read_nonce(&e),
        );

        if read_quest_payment(&e, &quest_id).is_some()
            || read_quest_reward(&e, &reward_id).is_some()
        {
            return Err(ContractError::RewardAlreadyExists);
        }

        let fee_amount = read_actual_fee(&e, fee_asset.clone())?;
        let to = read_protocol_treasury(&e).ok_or(ContractError::TreasuryNotFound)?;

        if reward_asset == fee_asset {
            let combined = total
                .checked_add(fee_amount)
                .ok_or(ContractError::InvalidAmount)?;
            take_asset(&e, &from, &fee_asset, combined);
        } else {
            take_asset(&e, &from, &fee_asset, fee_amount);
            take_asset(&e, &from, &reward_asset, total);
        }

        send_asset(&e, &to, &fee_asset, fee_amount);

        let reward = QuestRewardDetails {
            reward_id: reward_id.clone(),
            quest_id: quest_id.clone().into(),
            creator_id: creator_id.into(),
            platform: platform.into(),
            payer: from,
            asset: reward_asset,
            total,
            reward_amounts,
            created_at,
            starts_at,
            ends_at,
            status: QuestRewardStatus::Active,
        };

        write_quest_reward(&e, reward_id.clone(), reward);
        write_quest_payment(&e, &quest_id, reward_id.clone());
        increase_nonce(&e);
        Ok(reward_id)
    }

    // Updates the conversion rate for a supported fee asset.
    fn commit_winners(e: Env, quest_id: String, winners: Vec<String>) -> Result<(), ContractError> {
        let winner_authority =
            read_winner_authority(&e).ok_or(ContractError::WinnerAuthorityNotFound)?;

        winner_authority.require_auth();

        if read_quest_winners(&e, &quest_id).is_some() {
            return Err(ContractError::WinnersAlreadyCommitted);
        }

        let reward_id =
            read_quest_payment(&e, &quest_id).ok_or(ContractError::QuestPaymentNotFound)?;

        let mut reward =
            read_quest_reward(&e, &reward_id).ok_or(ContractError::RewardDetailsNotFound)?;

        // if reward.status != QuestRewardStatus::Active {
        //     return Err(ContractError::InvalidRewardStatus);
        // }

        if reward.ends_at >= now(&e) {
            return Err(ContractError::QuestActive);
        }

        if reward.reward_amounts.len() != winners.len() {
            return Err(ContractError::InvalidNumberOfWinners);
        }

        let mut winners_details: Vec<WinnerDetails> = Vec::new(&e);

        for (i, winner) in winners.iter().enumerate() {
            let amount = reward
                .reward_amounts
                .get(i as u32)
                .ok_or(ContractError::InvalidNumberOfWinners)?;

            winners_details.push_back(WinnerDetails {
                id: winner.into(),
                amount,
            });
        }

        reward.status = QuestRewardStatus::Claimable;

        write_quest_winners(&e, quest_id, winners_details);
        write_quest_reward(&e, reward_id, reward);

        Ok(())
    }

    fn get_quest_reward(e: Env, reward_id: BytesN<32>) -> Option<QuestRewardDetails> {
        read_quest_reward(&e, &reward_id)
    }
    fn get_quest_payment(e: Env, quest_id: String) -> Option<BytesN<32>> {
        read_quest_payment(&e, &quest_id)
    }

    // Updates the conversion rate for a supported fee asset.
    fn set_fee_asset_rate(e: Env, asset: Address, rate: i128) -> Result<(), ContractError> {
        authenticate_admin(&e);

        if rate <= 0 {
            return Err(ContractError::InvalidAmount);
        }

        if !read_is_supported_asset(&e, asset.clone()) {
            return Err(ContractError::UnsupportedAsset);
        }

        write_fee_asset_rate(&e, &asset, rate);
        Ok(())
    }

    fn get_is_supported_fee_asset(e: Env, asset: Address) -> bool {
        read_is_supported_asset(&e, asset)
    }

    fn get_supported_fee_assets(e: Env) -> Vec<Address> {
        read_supported_assets(&e)
    }

    fn get_fee_asset_rate(e: Env, asset: Address) -> Result<i128, ContractError> {
        read_fee_asset_rate(&e, &asset)
    }

    fn get_fee(e: Env, asset: Address) -> Result<i128, ContractError> {
        read_actual_fee(&e, asset)
    }

    fn upgrade(e: Env, new_wasm_hash: BytesN<32>) {
        authenticate_admin(&e);
        e.deployer().update_current_contract_wasm(new_wasm_hash);
    }
}

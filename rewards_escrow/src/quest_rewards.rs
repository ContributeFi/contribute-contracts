use soroban_sdk::{xdr::ToXdr, Address, BytesN, Env, String, Symbol, Vec};

use crate::{
    data::{DataKey, QuestRewardDetails, WinnerDetails},
    errors::ContractError,
};

/// Get current ledger timestamp.
pub fn now(e: &Env) -> u64 {
    e.ledger().timestamp()
}

pub fn read_nonce(e: &Env) -> u64 {
    e.storage()
        .persistent()
        .get::<_, u64>(&DataKey::Nonce)
        .unwrap_or(0)
}

pub fn increase_nonce(e: &Env) -> u64 {
    let next = read_nonce(e) + 1;

    e.storage().persistent().set(&DataKey::Nonce, &next);

    next
}

pub fn sum_amounts(amounts: Vec<i128>) -> Result<i128, ContractError> {
    let mut total: i128 = 0;

    for amount in amounts.iter() {
        if amount <= 0 {
            return Err(ContractError::InvalidAmount);
        }

        total = total
            .checked_add(amount)
            .ok_or(ContractError::InvalidAmount)?;
    }

    Ok(total)
}

pub fn generate_reward_id(
    e: &Env,
    quest_id: String,
    creator_id: String,
    platform: String,
    asset: Address,
    total: i128,
    reward_amounts: Vec<i128>,
    nonce: u64,
) -> BytesN<32> {
    let payload = (
        Symbol::new(e, "quest_reward_v1"),
        quest_id,
        creator_id,
        platform,
        asset,
        total,
        reward_amounts,
        nonce,
    );

    e.crypto().sha256(&payload.to_xdr(e)).into()
}

pub fn write_quest_reward(e: &Env, reward_id: BytesN<32>, reward: QuestRewardDetails) {
    e.storage()
        .persistent()
        .set(&DataKey::QuestReward(reward_id), &reward);
}

pub fn read_quest_reward(e: &Env, reward_id: &BytesN<32>) -> Option<QuestRewardDetails> {
    e.storage()
        .persistent()
        .get(&DataKey::QuestReward(reward_id.clone()))
}
pub fn write_quest_payment(e: &Env, quest_id: &String, reward_id: BytesN<32>) {
    e.storage()
        .persistent()
        .set(&DataKey::QuestPayment(quest_id.into()), &reward_id);
}

pub fn read_quest_payment(e: &Env, quest_id: &String) -> Option<BytesN<32>> {
    e.storage()
        .persistent()
        .get(&DataKey::QuestPayment(quest_id.into()))
}

pub fn write_quest_winners(e: &Env, quest_id: String, winners: Vec<WinnerDetails>) {
    e.storage()
        .persistent()
        .set(&DataKey::QuestWinners(quest_id.into()), &winners);
}

pub fn read_quest_winners(e: &Env, quest_id: &String) -> Option<Vec<WinnerDetails>> {
    e.storage()
        .persistent()
        .get(&DataKey::QuestWinners(quest_id.into()))
}

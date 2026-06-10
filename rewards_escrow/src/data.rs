use soroban_sdk::{contracttype, Address, Bytes, BytesN, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestRewardStatus {
    Active,
    Claimable,
}

#[contracttype]
#[derive(Clone)]
pub struct QuestRewardDetails {
    pub reward_id: BytesN<32>,
    pub quest_id: Bytes,
    pub creator_id: Bytes,
    pub platform: Bytes,
    pub payer: Address,
    pub asset: Address,
    pub total: i128,
    pub reward_amounts: Vec<i128>,
    pub created_at: u64,
    pub starts_at: u64,
    pub ends_at: u64,
    pub status: QuestRewardStatus,
}

#[contracttype]
#[derive(Clone)]
pub struct WinnerDetails {
    pub id: Bytes,
    pub amount: i128,
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    Nonce,
    BaseFeeAmount,
    BaseFeeAsset,
    AcceptableFeeConversion(Address),
    FeeAssetRate(Address),

    QuestReward(BytesN<32>),
    QuestPayment(Bytes),
    QuestWinners(Bytes),

    RewardClaimed(BytesN<32>, Bytes),
}

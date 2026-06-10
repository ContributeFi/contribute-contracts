use soroban_sdk::{contractevent, BytesN};

#[contractevent(topics = ["Deposit", "QuestReward"])]
pub struct QuestRewardDepositEvent {
    pub quest_id: BytesN<32>,
    pub reward_id: u64,
}

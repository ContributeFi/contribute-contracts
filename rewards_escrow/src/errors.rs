use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ContractError {
    UnsupportedAsset = 1001,
    FeeRateNotSet = 1005,
    InvalidAmount = 1007,
    BaseFeeAssetNotFound = 1009,
    BaseFeeAmountNotFound = 1011,
    TreasuryNotFound = 1013,
    InvalidTimeRange = 1015,
    RewardAlreadyExists = 1017,
    PlatformNotSupported = 1019,
    WinnerAuthorityNotFound = 1021,
    RewardDetailsNotFound = 1023,
    QuestActive = 1025,
    InvalidNumberOfWinners = 1027,
    WinnersAlreadyCommitted = 1029,
    QuestPaymentNotFound = 1035,
}

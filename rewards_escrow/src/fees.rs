use soroban_sdk::{Address, Env};

use crate::data::DataKey;
use crate::errors::ContractError;
use contribute_shared::{constants::RATE_PRECISION, tokens::read_is_supported_asset};

pub fn read_base_fee(e: &Env) -> Option<i128> {
    e.storage().instance().get(&DataKey::BaseFeeAmount)
}

pub fn write_base_fee(e: &Env, fee: i128) {
    e.storage().instance().set(&DataKey::BaseFeeAmount, &fee);
}

pub fn read_fee_asset_rate(e: &Env, asset: &Address) -> Result<i128, ContractError> {
    if !read_is_supported_asset(&e, asset.clone()) {
        return Err(ContractError::UnsupportedAsset);
    }

    e.storage()
        .persistent()
        .get(&DataKey::FeeAssetRate(asset.clone()))
        .ok_or(ContractError::FeeRateNotSet)
}

pub fn write_fee_asset_rate(e: &Env, asset: &Address, rate: i128) {
    e.storage()
        .persistent()
        .set(&DataKey::FeeAssetRate(asset.clone()), &rate);
}

pub fn delete_fee_asset_rate(e: &Env, asset: &Address) {
    e.storage()
        .persistent()
        .remove(&DataKey::FeeAssetRate(asset.clone()));
}

pub fn read_actual_fee(e: &Env, asset: Address) -> Result<i128, ContractError> {
    let fee_rate = read_fee_asset_rate(e, &asset)?;
    let base_fee = read_base_fee(e).ok_or(ContractError::InvalidAmount)?;

    if base_fee <= 0 || fee_rate <= 0 {
        return Err(ContractError::InvalidAmount);
    }

    base_fee
        .checked_mul(fee_rate)
        .and_then(|v| v.checked_add(RATE_PRECISION - 1))
        .and_then(|v| v.checked_div(RATE_PRECISION))
        .ok_or(ContractError::InvalidAmount)
}

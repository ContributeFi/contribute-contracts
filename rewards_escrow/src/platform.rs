use crate::errors::ContractError;
use soroban_sdk::String;
pub fn validate_platform(platform: &String) -> Result<(), ContractError> {
    let e = platform.env();

    if *platform == String::from_str(&e, "x")
        || *platform == String::from_str(&e, "discord")
        || *platform == String::from_str(&e, "telegram")
        || *platform == String::from_str(&e, "email")
        || *platform == String::from_str(&e, "tiktok")
        || *platform == String::from_str(&e, "sms")
    {
        return Ok(());
    }

    Err(ContractError::PlatformNotSupported)
}

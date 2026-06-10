#![no_std]
use soroban_sdk::{contracttype, Address, Env};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    WinnerAuthority,
    ProtocolTreasury,
}

// -----------------------------------------------------------------------------
// Admin
// -----------------------------------------------------------------------------

pub fn has_admin(e: &Env) -> bool {
    let key = DataKey::Admin;
    e.storage().instance().has(&key)
}


pub fn read_admin(e: &Env) -> Option<Address> {
    let key = DataKey::Admin;
    e.storage().instance().get(&key)
}


pub fn write_admin(e: &Env, admin: &Address) {
    let key = DataKey::Admin;
    e.storage().instance().set(&key, admin);
}

pub fn authenticate_admin(e: &Env) {
    let admin = read_admin(e).unwrap();
    admin.require_auth();
}

// -----------------------------------------------------------------------------
// Winner Authority
// -----------------------------------------------------------------------------

pub fn read_winner_authority(e: &Env) -> Option<Address> {
    let key = DataKey::WinnerAuthority;
    e.storage().instance().get(&key)
}


pub fn write_winner_authority(e: &Env, winner_authority: &Address) {
    let key = DataKey::WinnerAuthority;
    e.storage().instance().set(&key, winner_authority);
}


// -----------------------------------------------------------------------------
// Protocol Treasury
// -----------------------------------------------------------------------------

pub fn read_protocol_treasury(e: &Env) -> Option<Address> {
    let key = DataKey::ProtocolTreasury;
    e.storage().instance().get(&key)
}


pub fn write_protocol_treasury(e: &Env, protocol_treasury: &Address) {
    let key = DataKey::ProtocolTreasury;
    e.storage().instance().set(&key, protocol_treasury);
}


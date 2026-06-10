use soroban_sdk::{Env, IntoVal, Val};

use crate::constants::DAY_IN_LEDGERS;

// -----------------------------------------------------------------------------
// Instance TTL
// -----------------------------------------------------------------------------

/// Extends TTL for the contract's instance storage.

pub fn bump_instance(e: &Env) {
    let max_ttl = e.storage().max_ttl();

    e.storage()
        .instance()
        .extend_ttl(max_ttl - DAY_IN_LEDGERS, max_ttl);
}

// -----------------------------------------------------------------------------
// Persistent TTL
// -----------------------------------------------------------------------------

/// Extends TTL for a persistent storage entry.

pub fn bump_persistent<K>(e: &Env, key: &K)
where
    K: IntoVal<Env, Val>,
{
    let max_ttl = e.storage().max_ttl();

    e.storage()
        .persistent()
        .extend_ttl(key, max_ttl - DAY_IN_LEDGERS, max_ttl);
}

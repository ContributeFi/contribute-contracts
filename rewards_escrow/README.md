# Contribute Reward Escrow Contract

The **Contribute Reward Escrow Contract** manages reward escrow, fee collection, and winner distribution for contribution-based campaigns and quests.

It allows creators to lock rewards on-chain, commit winners after a quest ends, and maintain transparent reward allocation across supported platforms.

---

## Overview

The contract is responsible for:

- Escrowing quest rewards
- Collecting protocol fees
- Managing supported fee assets
- Committing winners after quest completion
- Tracking reward metadata and lifecycle
- Providing administrative configuration controls

---

# Features

## Reward Escrow

Creators can deposit rewards into escrow before a quest begins.

The contract:

- Validates quest configuration
- Stores reward details
- Locks reward assets
- Collects protocol fees
- Prevents duplicate reward creation

---

## Multi-Asset Fee Support

Protocol fees can be paid using supported assets.

Features include:

- Configurable fee assets
- Asset conversion rates
- Dynamic fee calculation
- Protocol treasury collection

---

## Winner Commitment

After a quest ends, an authorized winner authority can:

- Commit winners
- Validate winner counts
- Assign reward amounts
- Transition rewards into a claimable state

---

## Administrative Controls

Administrators can:

- Update admin accounts
- Configure base fees
- Add supported fee assets
- Remove supported fee assets
- Configure fee conversion rates
- Upgrade contract code

---

# Reward Lifecycle

```text
Reward Created
      │
      ▼
Active
      │
      ▼
Quest Ends
      │
      ▼
Winner Authority Commits Winners
      │
      ▼
Claimable
```

---

# Core Functions

## Constructor

### `__constructor`

Initializes contract configuration.

### Parameters

| Parameter         | Type    |
| ----------------- | ------- |
| admin             | Address |
| winner_authority  | Address |
| protocol_treasury | Address |
| base_fee          | i128    |

### Behavior

- Stores administrator
- Stores winner authority
- Stores treasury address
- Sets protocol base fee

---

# Reward Escrow

## `deposit_reward_escrow`

Creates a new reward escrow.

### Parameters

| Parameter      | Type      |
| -------------- | --------- |
| quest_id       | String    |
| creator_id     | String    |
| platform       | String    |
| from           | Address   |
| reward_asset   | Address   |
| total          | i128      |
| reward_amounts | Vec<i128> |
| fee_asset      | Address   |
| starts_at      | u64       |
| ends_at        | u64       |

### Validation

The contract validates:

- Creator authorization
- Supported platform
- Valid time range
- Positive reward amount
- Reward totals match winner allocations
- Unique reward creation

### Fee Handling

If:

```text
reward_asset == fee_asset
```

The contract collects:

```text
reward total + protocol fee
```

in a single transfer.

Otherwise:

```text
reward asset transfer
+
fee asset transfer
```

are processed separately.

### Result

Returns:

```rust
BytesN<32>
```

representing the generated reward identifier.

---

# Winner Management

## `commit_winners`

Commits winners after quest completion.

### Parameters

| Parameter | Type        |
| --------- | ----------- |
| quest_id  | String      |
| winners   | Vec<String> |

### Validation

The contract ensures:

- Winner authority approval
- Winners not previously committed
- Quest exists
- Quest has ended
- Winner count matches reward allocations

### Result

Reward status changes:

```text
Active → Claimable
```

and winner records are stored on-chain.

---

# Reward Queries

## `get_quest_reward`

Returns reward details.

### Parameters

| Parameter | Type       |
| --------- | ---------- |
| reward_id | BytesN<32> |

### Returns

```rust
Option<QuestRewardDetails>
```

---

## `get_quest_payment`

Returns the reward associated with a quest.

### Parameters

| Parameter | Type   |
| --------- | ------ |
| quest_id  | String |

### Returns

```rust
Option<BytesN<32>>
```

---

# Fee Management

## `set_base_fee`

Updates protocol base fee.

Admin only.

---

## `get_base_fee`

Returns configured base fee.

---

## `add_supported_fee_asset`

Adds a supported fee payment asset.

### Parameters

| Parameter | Type    |
| --------- | ------- |
| asset     | Address |
| rate      | i128    |

---

## `remove_supported_fee_asset`

Removes a supported fee asset.

---

## `set_fee_asset_rate`

Updates conversion rate for a supported fee asset.

Admin only.

---

## `get_fee_asset_rate`

Returns the configured conversion rate.

---

## `get_fee`

Calculates the actual fee amount for an asset.

---

## `get_is_supported_fee_asset`

Returns whether an asset is supported for fee payments.

---

## `get_supported_fee_assets`

Returns all supported fee assets.

---

# Administrative Functions

## `set_admin`

Transfers contract administration.

Admin only.

---

## `get_admin`

Returns current administrator.

---

## `upgrade`

Upgrades the contract WASM.

Admin only.

### Parameters

| Parameter     | Type       |
| ------------- | ---------- |
| new_wasm_hash | BytesN<32> |

---

# Data Model

## QuestRewardDetails

Stores:

- Reward identifier
- Quest identifier
- Creator identifier
- Platform
- Payer address
- Reward asset
- Total reward amount
- Individual reward allocations
- Creation timestamp
- Start timestamp
- End timestamp
- Reward status

---

## WinnerDetails

Stores:

- Winner identifier
- Assigned reward amount

---

## QuestRewardStatus

Possible states:

```text
Active
Claimable
```

---

# Security

The contract includes:

- Authorization enforcement using `require_auth`
- Admin-only configuration controls
- Winner-authority restricted winner commitment
- Duplicate reward protection
- Safe arithmetic validation
- Time-range validation
- Asset support validation
- Treasury-controlled fee collection

---

# Integration

The contract is designed to be used by:

- Contribute platform backend
- Quest management systems
- Reward distribution services
- Creator incentive programs
- Contribution marketplaces

---

# License

MIT

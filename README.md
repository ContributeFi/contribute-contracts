# Contribute

**Contribute** is a Soroban-based reward escrow protocol for managing contribution rewards, winner commitments, and protocol fee collection on Stellar.

The workspace is organized into modular crates that separate reward logic, access control, and shared utilities.

---

## Workspace Structure

```text
/contribute
├── rewards_escrow
├── access
└── shared
```

### Packages

#### rewards_escrow

Core reward escrow contract.

Responsibilities:

- Reward escrow creation
- Protocol fee collection
- Supported fee asset management
- Winner commitment
- Reward lifecycle management
- Administrative configuration

#### access

Shared access-control utilities.

Responsibilities:

- Administrator management
- Winner authority management
- Protocol treasury management
- Authorization helpers

#### shared

Shared utilities and reusable components.

Responsibilities:

- Token transfer helpers
- Supported asset management
- Shared types and helpers
- Cross-contract utilities

---

## Features

- Escrow rewards for contribution campaigns
- Commit winners after campaign completion
- Multi-asset fee support
- Configurable protocol fees
- Treasury fee collection
- Role-based administration
- Upgradeable contract architecture

---

## Development

### Requirements

- Rust 1.84+
- Soroban SDK 25.3.1
- Stellar CLI

### Build

```bash
cargo build --release
```

### Test

```bash
cargo test
```

### Format

```bash
cargo fmt
```

### Lint

```bash
cargo clippy
```

---

## Release Profile

Production builds are optimized for contract deployment:

- Size optimized (`opt-level = "z"`)
- Link-time optimization enabled
- Overflow checks enabled
- Panic abort strategy
- Symbols stripped

Build release artifacts:

```bash
cargo build --release
```

---

## Design Principles

### Modularity

Each crate has a clearly defined responsibility.

### Security

Authorization and validation are enforced at the contract level.

### Reusability

Common logic is extracted into shared crates to reduce duplication.

### Determinism

Contract behavior is predictable and consistent across executions.

---

## License

MIT

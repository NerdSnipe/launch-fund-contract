# Launch Fund Contract

A Solana Anchor program enabling collaborative funding pools with majority holder governance, arbiter oversight, and secure CPI-based launch to a Market-Maker program.

## Overview

Launch Fund allows multiple contributors to pool SOL into a shared vault for launching tokens. Key features:

- **Majority Holder Governance**: The largest contributor controls fund decisions (with creator tie-breaker)
- **Arbiter Oversight**: Platform arbiter can pause, unpause, or force refunds for dispute resolution
- **Withdrawal Fees**: Configurable fee (default 5%) split 60% platform / 40% remaining contributors
- **Dual-Approval Launch**: Both creator and majority holder must approve launch parameters
- **Secure Fund Flow**: Funds can only go to contributors (refunds/withdrawals) or a verified Market-Maker program

## Prerequisites

- [Rust](https://rustup.rs/) (1.70.0 or later)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools) (1.18.0 or later)
- [Anchor](https://www.anchor-lang.com/docs/installation) (0.32.1)
- [Node.js](https://nodejs.org/) (18.0 or later)
- [Yarn](https://yarnpkg.com/)

## Installation

```bash
# Clone the repository
git clone <repository-url>
cd launch-fund-contract

# Install dependencies
yarn install

# Build the program
anchor build
```

## Local Development

### Run Tests Locally

```bash
# Run all tests on localnet
anchor test

# Run tests with verbose output
anchor test -- --verbose
```

### Start Local Validator

```bash
# Start a local Solana validator
solana-test-validator

# In another terminal, deploy and test
anchor deploy
```

## Devnet Deployment

### 1. Configure Solana CLI for Devnet

```bash
# Set cluster to devnet
solana config set --url devnet

# Verify configuration
solana config get
```

### 2. Create or Use Existing Wallet

```bash
# Create a new keypair (if needed)
solana-keygen new --outfile ~/.config/solana/devnet-deployer.json

# Or use existing keypair
solana config set --keypair ~/.config/solana/id.json

# Check your wallet address
solana address
```

### 3. Fund Your Wallet

```bash
# Request airdrop (2 SOL per request, may need multiple)
solana airdrop 2

# Check balance (need ~4 SOL for deployment)
solana balance
```

If airdrops are rate-limited, use the [Solana Faucet](https://faucet.solana.com/).

### 4. Update Anchor.toml for Devnet

Edit `Anchor.toml`:

```toml
[provider]
cluster = "devnet"
wallet = "~/.config/solana/id.json"
```

### 5. Build and Deploy

```bash
# Build the program
anchor build

# Get your program ID
solana address -k target/deploy/launch_fund_contract-keypair.json

# Update program ID in:
# - Anchor.toml (programs.devnet section)
# - programs/launch-fund-contract/src/lib.rs (declare_id!)

# Deploy to devnet
anchor deploy --provider.cluster devnet

# Verify deployment
solana program show <PROGRAM_ID>
```

### 6. Run Tests on Devnet

```bash
# Run tests against devnet
anchor test --provider.cluster devnet --skip-local-validator
```

## Interacting with the Deployed Program

### Using Anchor Client (TypeScript)

```typescript
import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey, Keypair, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { LaunchFundContract } from "./target/types/launch_fund_contract";

// Connect to devnet
const connection = new anchor.web3.Connection("https://api.devnet.solana.com");
const wallet = anchor.Wallet.local();
const provider = new anchor.AnchorProvider(connection, wallet, {});
anchor.setProvider(provider);

// Load the program
const program = anchor.workspace.LaunchFundContract as Program<LaunchFundContract>;

// Create a new fund
async function createFund() {
  const projectName = "MyProject";
  const [launchFund] = PublicKey.findProgramAddressSync(
    [Buffer.from("launch_fund"), wallet.publicKey.toBuffer(), Buffer.from(projectName)],
    program.programId
  );
  const [vault] = PublicKey.findProgramAddressSync(
    [Buffer.from("vault"), launchFund.toBuffer()],
    program.programId
  );
  const [contributor] = PublicKey.findProgramAddressSync(
    [Buffer.from("contributor"), launchFund.toBuffer(), wallet.publicKey.toBuffer()],
    program.programId
  );

  const tx = await program.methods
    .initializeFund(
      projectName,
      "My awesome project",
      "https://myproject.com",
      500, // 5% withdrawal fee
      new anchor.BN(LAMPORTS_PER_SOL) // 1 SOL initial deposit
    )
    .accounts({
      creator: wallet.publicKey,
      launchFund,
      vault,
      creatorContributor: contributor,
      arbiter: new PublicKey("<ARBITER_PUBKEY>"),
      platformFeeWallet: new PublicKey("<PLATFORM_FEE_WALLET>"),
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .rpc();

  console.log("Fund created:", tx);
  console.log("Launch Fund PDA:", launchFund.toString());
}
```

### Using Solana CLI

```bash
# View program logs
solana logs <PROGRAM_ID>

# View account data
solana account <LAUNCH_FUND_PDA>
```

## Program Architecture

### Accounts

| Account | Description | PDA Seeds |
|---------|-------------|-----------|
| `LaunchFund` | Main fund state | `["launch_fund", creator, project_name]` |
| `Vault` | SOL vault (system account) | `["vault", launch_fund]` |
| `Contributor` | Contributor record | `["contributor", launch_fund, wallet]` |
| `WithdrawalRequest` | Pending withdrawal | `["withdrawal", launch_fund, contributor, request_id]` |

### Instructions

| Instruction | Description | Authorization |
|-------------|-------------|---------------|
| `initialize_fund` | Create new fund | Any wallet |
| `deposit` | Deposit SOL | Any wallet |
| `request_withdrawal` | Request withdrawal | Contributor |
| `cancel_withdrawal_request` | Cancel pending request | Request owner |
| `approve_withdrawal` | Approve withdrawal | Majority Holder |
| `deny_withdrawal` | Deny withdrawal | Majority Holder |
| `propose_launch_params` | Propose token params | Creator or Majority Holder |
| `approve_launch_params` | Approve params | Other party |
| `reject_launch_params` | Reject params | Other party |
| `initiate_refund` | Start refund process | Majority Holder |
| `claim_refund` | Claim individual refund | Contributor |
| `lock_and_launch` | Send to Market-Maker | Majority Holder |
| `arbiter_pause_fund` | Pause for investigation | Arbiter |
| `arbiter_unpause_fund` | Resume operations | Arbiter |
| `arbiter_approve_withdrawal` | Override denial | Arbiter |
| `arbiter_deny_withdrawal` | Deny request | Arbiter |
| `arbiter_force_refund` | Force refund | Arbiter |

### Fund States

```
Open → Paused → Open (arbiter can pause/unpause)
Open → Refunding → Refunded (majority holder or arbiter initiates)
Open → Locked (launch to Market-Maker)
```

## Fee Structure

### Withdrawal Fees

- **Total Fee**: Configurable (default 5%, max 100%)
- **Platform Share**: 60% of fee
- **Fund Share**: 40% of fee (distributed to remaining contributors)

### Arbiter Fee

- **Additional**: 0.5% on arbiter-approved withdrawals
- **Goes to**: Platform fee wallet

### Protocol Fees

| Fee Type | Amount | When Charged |
|----------|--------|--------------|
| Fund Creation | 0.02 SOL | Creating a new LaunchFund |
| Contributor Creation | 0.002 SOL | New contributor's first deposit |

Note: The creator does NOT pay the contributor creation fee when initializing a fund (only the fund creation fee).

## How to Change Platform Fee Details

### Changing Fee Amounts

Protocol fees are defined in `programs/launch-fund-contract/src/constants.rs`:

```rust
// ============================================================================
// PROTOCOL FEES
// ============================================================================

/// Fee charged when creating a new Launch Fund (0.02 SOL)
pub const FUND_CREATION_FEE: u64 = 20_000_000;

/// Fee charged when a new contributor joins a fund (0.002 SOL)
pub const CONTRIBUTOR_CREATION_FEE: u64 = 2_000_000;
```

**To change the fee amounts:**

1. Edit `constants.rs` and update the values (amounts are in lamports, 1 SOL = 1,000,000,000 lamports):

   ```rust
   // Example: Change fund creation fee to 0.05 SOL
   pub const FUND_CREATION_FEE: u64 = 50_000_000;

   // Example: Change contributor fee to 0.005 SOL
   pub const CONTRIBUTOR_CREATION_FEE: u64 = 5_000_000;

   // Example: Disable a fee entirely
   pub const FUND_CREATION_FEE: u64 = 0;
   ```

2. Update the test fixtures in `tests/fixtures/test-data.ts` to match:

   ```typescript
   // Protocol fees (must match constants.rs)
   export const FUND_CREATION_FEE = new BN(50_000_000); // 0.05 SOL
   export const CONTRIBUTOR_CREATION_FEE = new BN(5_000_000); // 0.005 SOL
   ```

3. Rebuild and redeploy:

   ```bash
   anchor build
   anchor deploy --provider.cluster <cluster>
   ```

**Important:** Changing fee amounts requires redeploying the program. Existing funds will use the new fee structure for future operations.

### Changing the Platform Fee Wallet Address

The platform fee wallet is set **per fund** when a LaunchFund is created. This address receives:
- Fund creation fees (0.02 SOL)
- Contributor creation fees (0.002 SOL)
- 60% of withdrawal fees
- Arbiter fees (0.5%)

**The platform fee wallet is immutable after fund creation** for security reasons.

**To use a different platform fee wallet for new funds:**

When calling `initializeFund`, pass the desired platform fee wallet address:

```typescript
await program.methods
  .initializeFund(
    projectName,
    description,
    platformUrl,
    withdrawalFeeBps,
    initialDeposit
  )
  .accounts({
    creator: wallet.publicKey,
    launchFund,
    vault,
    creatorContributor,
    arbiter: arbiterPubkey,
    platformFeeWallet: new PublicKey("<YOUR_PLATFORM_FEE_WALLET>"), // Set your address here
    systemProgram: anchor.web3.SystemProgram.programId,
  })
  .rpc();
```

**For a frontend or platform integration:**

Store your platform fee wallet address in an environment variable or configuration:

```typescript
// config.ts
export const PLATFORM_CONFIG = {
  platformFeeWallet: new PublicKey("YourPlatformWalletAddressHere123456789"),
  arbiter: new PublicKey("YourArbiterAddressHere123456789"),
};
```

Then use it consistently when creating funds:

```typescript
import { PLATFORM_CONFIG } from "./config";

await initializeFund({
  // ... other params
  platformFeeWallet: PLATFORM_CONFIG.platformFeeWallet,
  arbiter: PLATFORM_CONFIG.arbiter,
});
```

### Changing Withdrawal Fee Percentages

Withdrawal fee percentages are also in `constants.rs`:

```rust
/// Platform's share of withdrawal fees (60%)
pub const PLATFORM_FEE_SHARE_PERCENT: u8 = 60;

/// Fund's share of withdrawal fees (40%) - stays in vault
pub const FUND_FEE_SHARE_PERCENT: u8 = 40;

/// Arbiter fee in basis points (0.5% = 50 bps)
pub const ARBITER_FEE_BPS: u16 = 50;
```

These require a program redeploy to change. The per-fund withdrawal fee rate (default 5%) is set during fund creation and is also immutable.

### Fee Flow Summary

```
FUND CREATION:
  Creator ──┬──> Vault (initial_deposit)
            └──> Platform Fee Wallet (FUND_CREATION_FEE: 0.02 SOL)

NEW CONTRIBUTOR DEPOSIT:
  Depositor ──┬──> Vault (deposit_amount)
              └──> Platform Fee Wallet (CONTRIBUTOR_CREATION_FEE: 0.002 SOL)

EXISTING CONTRIBUTOR DEPOSIT:
  Depositor ────> Vault (deposit_amount)
                  [No additional fee]

WITHDRAWAL (approved by majority holder):
  Vault ──┬──> Contributor (amount - totalFee)
          ├──> Platform Fee Wallet (60% of fee)
          └──> Vault (40% of fee retained)

WITHDRAWAL (approved by arbiter):
  Vault ──┬──> Contributor (amount - totalFee - arbiterFee)
          ├──> Platform Fee Wallet (60% of fee + arbiterFee)
          └──> Vault (40% of fee retained)
```

## Configuration

### Constants (constants.rs)

```rust
pub const ARBITER_FEE_BPS: u16 = 50;           // 0.5%
pub const PLATFORM_FEE_SHARE_PERCENT: u8 = 60; // 60% of fees to platform
pub const MAX_WITHDRAWAL_FEE_BPS: u16 = 10_000; // 100% max
pub const MAX_UNLOCK_MILESTONES: usize = 12;

// Protocol Fees
pub const FUND_CREATION_FEE: u64 = 20_000_000;      // 0.02 SOL
pub const CONTRIBUTOR_CREATION_FEE: u64 = 2_000_000; // 0.002 SOL
```

### String Limits

- Project name: 32 characters
- Description: 256 characters
- Platform URL: 128 characters
- Token symbol: 10 characters
- Token name: 32 characters
- Metadata URI: 128 characters

## Security Considerations

1. **PDA Signing**: All vault transfers use CPI with PDA signing
2. **Dual Approval**: Launch parameters require both creator and majority holder
3. **Arbiter Limits**: Arbiter cannot launch funds to Market-Maker or redirect funds; can only approve refunds/withdrawals
4. **CPI Verification**: Market-Maker program ID is hard-coded and verified

## Troubleshooting

### Insufficient Funds for Deployment

```bash
# Check balance
solana balance

# Request more airdrops (rate limited)
solana airdrop 2

# Use faucet: https://faucet.solana.com/
```

### Program Already Deployed

```bash
# Upgrade existing program
anchor upgrade target/deploy/launch_fund_contract.so --program-id <PROGRAM_ID>
```

### Transaction Too Large

If transactions fail due to size:
- Reduce number of accounts
- Split into multiple transactions
- Use lookup tables (if needed)

### Account Not Found

```bash
# Verify PDA derivation
# Check seeds match exactly what program expects
```

## Development

### Project Structure

```
programs/launch-fund-contract/src/
├── lib.rs                    # Program entry point
├── constants.rs              # Configuration constants
├── errors.rs                 # Error definitions
├── events.rs                 # Event structs
├── state/                    # Account definitions
├── instructions/             # Instruction handlers
│   ├── initialize.rs
│   ├── deposit.rs
│   ├── withdrawal/
│   ├── launch_params/
│   ├── finalize/
│   └── arbiter/
└── utils/                    # Helper functions

tests/
├── launch-fund-contract.ts   # Main test suite
├── utils/helpers.ts          # Test utilities
└── fixtures/test-data.ts     # Test constants
```

### Running Specific Tests

```bash
# Run specific test file
anchor test -- --grep "Initialize Fund"

# Run with increased timeout
anchor test -- --timeout 60000
```

## License

ISC

## Contributing

1. Fork the repository
2. Create a feature branch
3. Write tests for new functionality
4. Ensure all tests pass
5. Submit a pull request

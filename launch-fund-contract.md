# Launch Fund Contract - Overview

## What Is This?

The Launch Fund is a shared savings pool where multiple contributors can combine their money to fund a token launch project. Think of it like a group piggy bank with clear rules about who controls it, how money can be taken out, and what happens when the project is ready to launch.

---

## How It Works

### Starting the Fund

When a new Launch Fund is created, three things are established:
1. A secure vault where all contributions are held
2. An arbiter (the Token Pumper platform) who can step in to resolve disputes
3. The creator becomes the first contributor and initial decision-maker

### Contributing to the Fund

Anyone can contribute money (SOL) to the fund. When you contribute:
- Your money goes into the shared vault
- You receive ownership in the fund proportional to your contribution
- If you contribute 30 SOL to a 100 SOL fund, you own 30% of the fund
- Your wallet address and contribution amount are permanently recorded

### Who's in Charge?

The person who has contributed the most money is called the **Majority Holder**. This person has special powers because they have the most at stake. If Alice contributed 60 SOL and Bob contributed 40 SOL, Alice is the Majority Holder and makes the decisions.

If the Majority Holder withdraws some of their funds and someone else now has the largest contribution, control automatically transfers to that new person.

**Tie-Breaker Rule:** If two people have contributed the exact same amount, the original creator of the fund wins the tie. This ensures there's always a clear decision-maker.

---

## What Can Each Person Do?

### Contributors (Everyone in the Fund)
- Add more money to the fund at any time
- Request to withdraw their contribution (subject to approval)
- View the current status of the fund and all contributions

### Majority Holder (Largest Contributor)

The Majority Holder has the power to make key decisions:

- **Approve or Deny Withdrawals:** When someone asks to leave, the Majority Holder decides whether to let them take their money back
- **Propose Launch Parameters:** Suggest the token name, symbol, and unlock schedule for the launch
- **Approve Launch Parameters:** If the creator proposed the parameters, the Majority Holder must approve them (and vice versa)
- **Launch the Project:** Once parameters are approved, initiate the transfer to the Market-Making Contract
- **Cancel and Refund Everyone:** If the project falls through, initiate a refund process for all contributors

### Arbiter (Token Pumper Platform)

The Arbiter is a **dispute resolution service** - not a fund manager. The Arbiter exists to protect contributors from abuse, not to control fund outcomes.

**What the Arbiter CAN do:**
- Approve withdrawals that were unfairly denied by the Majority Holder
- Force a refund to all contributors if the fund is abandoned or abusive
- Pause the fund for investigation
- Unpause the fund after investigation

**What the Arbiter CANNOT do:**
- Launch the project (the Arbiter doesn't know the tokenomics or contributor intentions)
- Set or change launch parameters (that's for the creator and Majority Holder to decide)
- Transfer funds to any address outside the contributor list
- Redirect funds anywhere except back to contributors

This limited scope is intentional. Even if the Arbiter account were compromised, an attacker could only return funds to their rightful owners - they could not steal the vault.

**Arbiter Processing Fee:**
When the Arbiter intervenes, a small processing fee of **0.5%** is charged to compensate the platform for dispute resolution work. This fee applies to:
- Arbiter-approved withdrawals
- Arbiter-forced refunds

---

## The Launch Process

### Step 1: Propose Launch Parameters

Before launching, the token details must be agreed upon. Either the creator or the Majority Holder proposes:

| Parameter | Description | Example |
|-----------|-------------|---------|
| **Token Symbol** | Short ticker symbol | PUMP |
| **Token Name** | Full name of the token | Pump Token |
| **Unlock Schedule** | When contributors receive their tokens | 25% at 30 days, 25% at 60 days, 50% at 90 days |
| **Metadata URI** | Link to token logo and details | (optional) |

### Step 2: Approve Launch Parameters

- If **different people** hold the creator and Majority Holder roles: The other party must review and approve the proposed parameters
- If the **same person** is both creator and Majority Holder: They can approve their own proposal (since they control both roles)

This dual-approval ensures no single person can unilaterally decide the token details unless they legitimately hold both roles.

### Step 3: Execute Launch

Once parameters are approved, the Majority Holder can execute the launch. This:
1. Transfers all funds to the Market-Making Contract
2. Locks the Launch Fund permanently
3. Sends all contributor information to the Market-Making Contract

**Important:** Only the Majority Holder can execute the launch. The Arbiter cannot launch on behalf of the fund - they don't have visibility into the project's tokenomics, timeline, or contributor intentions.

---

## Security: How Your Funds Are Protected

### The Cross-Program Invocation (CPI) Model

**The Problem We Solved:**
In a less secure design, the Majority Holder would simply send funds to an address they claim is the Market-Making Contract. This creates risk—what if they send it to the wrong address (accidentally or maliciously)?

**Our Solution:**
The Launch Fund contract has the Market-Making Contract's identity **hard-coded** into its programming. When you launch:

1. The Launch Fund **verifies** the destination is actually the official Market-Making Contract
2. It then **directly calls** the Market-Making Contract's receiving function
3. The Market-Making Contract **validates** the incoming data before accepting

This is like having a secure direct line between two bank vaults, rather than handing cash to a messenger and hoping they deliver it correctly.

**What This Means For You:**
- Funds can **only** go to the verified Market-Making Contract
- No human can redirect funds elsewhere - not even the Majority Holder or Arbiter
- The destination is mathematically verified by the blockchain itself

### Arbiter Security Constraints

The Arbiter's powers are intentionally limited to **protecting contributors**, not controlling outcomes:

| Arbiter Action | Where Funds Go | Can Be Abused? |
|----------------|----------------|----------------|
| Approve withdrawal | Back to the requesting contributor | No - funds return to rightful owner |
| Force refund | Back to all contributors | No - everyone gets their money back |
| Pause/Unpause | Funds don't move | No - just freezes operations |

Even with full Arbiter access, an attacker cannot:
- Send funds to their own wallet
- Send funds to any address not in the contributor list
- Launch the fund (which would require knowing tokenomics)

### What Gets Sent to the Market-Making Contract

When the launch executes, the following information is securely transferred:

| Data | Purpose |
|------|---------|
| **Total SOL Amount** | The entire vault balance |
| **Token Symbol & Name** | To create the token |
| **Unlock Schedule** | When contributors can claim tokens |
| **All Contributor Addresses** | So they can claim their tokens |
| **Each Contributor's Amount** | Their exact contribution |
| **Each Contributor's Percentage** | Their ownership share (calculated automatically) |
| **Arbiter Address** | For ongoing governance of the Market-Making Contract |

The Market-Making Contract uses this information to set up the token launch and manage the unlock schedule. See **[Market-Making Contract Documentation](market-maker-contract.md)** for details on what happens after launch.

---

## The Lifecycle of a Fund

```
┌─────────────────────────────────────────────────────────────────────────┐
│                                                                         │
│   CREATE FUND (with initial deposit)                                    │
│       │                                                                 │
│       ▼                                                                 │
│   ┌─────────┐                                                           │
│   │  OPEN   │◄─────────────────────────────────┐                        │
│   └────┬────┘                                  │                        │
│        │                                       │                        │
│        ├── Contributors deposit                │                        │
│        ├── Contributors request withdrawals    │                        │
│        ├── Majority Holder approves/denies     │                        │
│        ├── Launch parameters proposed          │                        │
│        ├── Launch parameters approved          │                        │
│        ├── Arbiter resolves disputes ──────────┘                        │
│        │                                                                │
│        ▼                                                                │
│   DECISION POINT (Majority Holder only for launch)                      │
│        │                                                                │
│   ┌────┴────┬─────────────┬─────────────┐                               │
│   ▼         ▼             ▼             ▼                               │
│ LOCKED   REFUNDING     PAUSED      (Continue                            │
│          (claim-       (Arbiter     in OPEN)                            │
│           based)       only)                                            │
│   │         │             │                                             │
│   │         ▼             │                                             │
│   │    Contributors       │                                             │
│   │    claim refunds      │                                             │
│   │         │             │                                             │
│   │         ▼             │                                             │
│   │    REFUNDED           │                                             │
│   │    (when all          │                                             │
│   │     claimed)          │                                             │
│   │                       │                                             │
│   │         ▲             │                                             │
│   │         └─────────────┘                                             │
│   │         (Arbiter can force                                          │
│   │          refund from Paused)                                        │
│   │                                                                     │
│   ▼                                                                     │
│ Funds sent to Market-Making Contract via secure CPI                     │
│ (See market-maker-contract.md for next steps)                           │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

### Fund Statuses Explained

| Status | What It Means | What's Allowed |
|--------|---------------|----------------|
| **Open** | Normal operation | Everything: deposits, withdrawal requests, approvals, launch |
| **Paused** | Under investigation by Arbiter | Only deposits allowed; all other actions frozen |
| **Refunding** | Majority Holder or Arbiter initiated refund | Contributors claim their funds individually |
| **Refunded** | All contributors have claimed their refunds | Terminal state; fund is closed |
| **Locked** | Successfully launched to Market-Making Contract | Terminal state; see Market-Making Contract |

---

## Withdrawal Process

When a contributor wants to leave the fund:

1. **Request:** The contributor submits a withdrawal request specifying how much they want to withdraw (partial or full amount)
2. **Review:** The Majority Holder sees the pending request
3. **Decision:** The Majority Holder approves or denies the request
4. **Appeal (if needed):** If denied unfairly, the contributor can contact Token Pumper support
5. **Resolution:** The Arbiter can override and approve the withdrawal
6. **Payout:** Approved withdrawals are processed with applicable fees

### Fee Breakdown: Normal Withdrawal (Majority Holder Approved)

| Recipient | Amount | Purpose |
|-----------|--------|---------|
| Platform | 60% of withdrawal fee | Supports platform operations |
| Stays in Fund | 40% of withdrawal fee | Benefits remaining contributors |
| Contributor | Remainder | Their withdrawal |

**Example:** 100 SOL withdrawal with 5% fund fee
```
Withdrawal amount:     100.00 SOL
Fund fee (5%):          -5.00 SOL
  → Platform (60%):      3.00 SOL
  → Stays in fund (40%): 2.00 SOL
Contributor receives:   95.00 SOL
```

### Fee Breakdown: Arbiter-Approved Withdrawal

When the Arbiter overrides a denial, an additional processing fee applies:

| Recipient | Amount | Purpose |
|-----------|--------|---------|
| Platform | 60% of withdrawal fee | Supports platform operations |
| Stays in Fund | 40% of withdrawal fee | Benefits remaining contributors |
| Platform | 0.5% Arbiter fee | Dispute resolution compensation |
| Contributor | Remainder | Their withdrawal |

**Example:** 100 SOL withdrawal with 5% fund fee + Arbiter intervention
```
Withdrawal amount:       100.00 SOL
Fund fee (5%):            -5.00 SOL
  → Platform (60%):        3.00 SOL
  → Stays in fund (40%):   2.00 SOL
Arbiter fee (0.5%):       -0.50 SOL → Platform
Contributor receives:     94.50 SOL
```

---

## Refund Process

If the project is cancelled, the Majority Holder (or Arbiter) can initiate a refund:

1. **Initiate:** Majority Holder or Arbiter triggers the refund process
2. **Status Changes:** Fund enters "Refunding" status
3. **Individual Claims:** Each contributor calls the claim function to receive their funds
4. **Completion:** Once all contributors have claimed, the fund status becomes "Refunded"

### Refund Fee Structure

| Initiated By | Fee | Rationale |
|--------------|-----|-----------|
| Majority Holder | **No fee** | Normal project cancellation |
| Arbiter | **0.5%** | Compensates platform for emergency intervention |

**Why claim-based?** This approach is more reliable on the blockchain. Instead of one massive transaction trying to pay everyone at once (which could fail with many contributors), each person claims their own refund when ready.

---

## Fees Summary

| Scenario | Fund Fee | Arbiter Fee | Total Fee |
|----------|----------|-------------|-----------|
| Withdrawal (Majority Holder approved) | Configurable (e.g., 5%) | None | Fund fee only |
| Withdrawal (Arbiter approved) | Configurable (e.g., 5%) | 0.5% (hard-coded) | Fund fee + 0.5% |
| Refund (Majority Holder initiated) | None | None | **No fee** |
| Refund (Arbiter initiated) | None | 0.5% (hard-coded) | **0.5% only** |

---

## Safety Features

### Your Money is Secure
- Funds are held in a secure vault controlled by the smart contract
- No single person can take money without following the rules
- All transactions are recorded on the blockchain and publicly visible
- Launch destination is **hard-coded** and cannot be changed

### Protection Against Abuse
- The Arbiter can intervene if the Majority Holder acts unfairly
- The Arbiter **cannot** redirect funds anywhere except back to contributors
- All actions are transparent and traceable
- The platform monitors for suspicious activity
- Dual-approval required for launch parameters (when roles are separate)

### Clear Rules
- The rules are written into the smart contract and cannot be changed
- Everyone knows exactly how the fund works before contributing
- No surprises or hidden terms
- Fee percentages are locked at fund creation
- Arbiter fee (0.5%) is hard-coded and consistent across all funds

### Secure Launch (CPI Model)
- Funds can **only** be sent to the official Market-Making Contract
- The destination is verified by code, not by humans
- Even the Arbiter cannot redirect funds to an unauthorized address
- Even the Arbiter cannot initiate a launch
- All contributor data is transferred securely and completely

---

## Glossary

| Term | Definition |
|------|------------|
| **Contributor** | Anyone who has deposited money into the fund |
| **Majority Holder** | The contributor with the largest stake; controls fund decisions |
| **Creator** | The person who created the fund; has tie-breaker privileges |
| **Arbiter** | The platform's dispute resolution account; can approve withdrawals and force refunds, but cannot launch or redirect funds |
| **Vault** | The secure account where all contributions are held |
| **Market-Making Contract** | The contract that receives funds at launch (see separate documentation) |
| **Launch Parameters** | Token details (symbol, name, unlock schedule) that must be approved before launch |
| **CPI (Cross-Program Invocation)** | Secure method for one contract to call another, ensuring funds go to the right place |
| **Lock** | Finalizing the fund and sending money to the Market-Making Contract |
| **Refund** | Returning everyone's money when a project is cancelled |
| **Unlock Schedule** | The timeline defining when contributors can claim their tokens after launch |
| **Arbiter Fee** | A hard-coded 0.5% fee charged when the Arbiter intervenes in disputes |

---

## Related Documentation

- **[Market-Making Contract](market-maker-contract.md)** - What happens after the Launch Fund transfers to the Market-Making Contract, including token creation, liquidity management, and the unlock/claim process for contributors.

---

## Frequently Asked Questions

**What happens if the Majority Holder disappears?**
The Arbiter can step in to approve pending withdrawals or initiate a refund for everyone. The Arbiter cannot launch the project - that requires knowledge of tokenomics that only the contributors have.

**Can the Majority Holder take everyone's money?**
No. The Majority Holder can only:
1. Approve sending funds to the **verified** Market-Making Contract (launch)
2. Initiate refunds back to contributors

They cannot redirect funds anywhere else. The destination is hard-coded into the contract.

**Can the Arbiter take everyone's money?**
No. The Arbiter can only:
1. Approve pending withdrawal requests (funds go back to the contributor who requested)
2. Force refunds (funds go back to all contributors)

The Arbiter cannot send funds to any address outside the contributor list, and cannot launch the project.

**What if I disagree with a decision?**
Contact Token Pumper support. The Arbiter can review the situation and approve your withdrawal if it was unfairly denied. A small 0.5% processing fee applies.

**Can the rules change after I contribute?**
No. The fee percentage and core rules are set when the fund is created and cannot be modified.

**Can the launch destination be changed?**
No. The Market-Making Contract address is built into the Launch Fund's code. This is a security feature that protects your funds.

**Is this fully decentralized?**
No, and intentionally so. The Arbiter role allows our platform to provide customer support and dispute resolution. However, the Arbiter's powers are strictly limited - they can only return funds to contributors, never redirect them elsewhere. This is clearly disclosed, and all Arbiter actions are visible on the blockchain.

**What if I only want to withdraw part of my contribution?**
Partial withdrawals are supported. You can request any amount up to your total contribution.

**How do I know my percentage ownership?**
Your percentage is calculated automatically: (Your Contribution ÷ Total Fund) × 100. This is recalculated after every deposit or withdrawal.

**What happens to my ownership percentage after launch?**
Your exact percentage is recorded and sent to the Market-Making Contract. You'll be able to claim tokens according to the unlock schedule based on this percentage. See the Market-Making Contract documentation for details.

**Who decides the unlock schedule?**
The unlock schedule is proposed by the creator or Majority Holder and must be approved by the other party (unless the same person holds both roles). Once approved, it cannot be changed.

**Why is there a fee when the Arbiter helps me?**
The 0.5% Arbiter fee compensates the platform for the time and effort required to investigate disputes and make fair decisions. It also discourages frivolous appeals while still providing a fair exit path for genuinely wronged contributors.

---

## Summary

The Launch Fund provides a secure, transparent way to pool funds for a token launch:

1. **Contribute** SOL to join the fund
2. **Governance** by the largest contributor (Majority Holder)
3. **Oversight** by the platform (Arbiter) for dispute resolution only
4. **Secure launch** via hard-coded destination (CPI model)
5. **Fair distribution** based on contribution percentages
6. **Flexible exit** through the withdrawal request process
7. **Full transparency** with all actions recorded on-chain
8. **Constrained Arbiter** that can only return funds to contributors

Your funds are protected by smart contract rules that cannot be changed, and the launch destination is mathematically verified to ensure your money goes exactly where it should. Even the platform (Arbiter) cannot redirect your funds - they can only help return them to you.
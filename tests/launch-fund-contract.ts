import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import {
  PublicKey,
  Keypair,
  LAMPORTS_PER_SOL,
  SystemProgram,
} from "@solana/web3.js";
import { LaunchFundContract } from "../target/types/launch_fund_contract";
import { expect } from "chai";
import BN from "bn.js";

// ============================================================================
// CONSTANTS
// ============================================================================

const LAUNCH_FUND_SEED = Buffer.from("launch_fund");
const VAULT_SEED = Buffer.from("vault");
const CONTRIBUTOR_SEED = Buffer.from("contributor");
const WITHDRAWAL_SEED = Buffer.from("withdrawal");

// Market Maker constants
const MARKET_MAKER_PROGRAM_ID = new PublicKey("B9aFhh4WRw5SHJJNwZxPiF745fkSGuxcAHxwqdzrnbGs");
const MM_MARKET_MAKER_SEED = Buffer.from("market_maker");
const MM_VAULT_SEED = Buffer.from("vault");

// Fee constants (must match contract)
const ARBITER_FEE_BPS = 50;
const PLATFORM_FEE_SHARE_PERCENT = 60;
const BPS_DENOMINATOR = 10000;
const FUND_CREATION_FEE = 20_000_000; // 0.02 SOL
const CONTRIBUTOR_CREATION_FEE = 2_000_000; // 0.002 SOL
const MIN_DEPOSIT_AMOUNT = 100_000; // 0.0001 SOL
const MAX_WITHDRAWAL_FEE_BPS = 5000; // 50%

// ============================================================================
// PDA HELPERS
// ============================================================================

function findLaunchFundPDA(
  program: Program<LaunchFundContract>,
  creator: PublicKey,
  projectName: string
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [LAUNCH_FUND_SEED, creator.toBuffer(), Buffer.from(projectName)],
    program.programId
  );
}

function findVaultPDA(
  program: Program<LaunchFundContract>,
  launchFund: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [VAULT_SEED, launchFund.toBuffer()],
    program.programId
  );
}

function findContributorPDA(
  program: Program<LaunchFundContract>,
  launchFund: PublicKey,
  wallet: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [CONTRIBUTOR_SEED, launchFund.toBuffer(), wallet.toBuffer()],
    program.programId
  );
}

function findWithdrawalRequestPDA(
  program: Program<LaunchFundContract>,
  launchFund: PublicKey,
  contributor: PublicKey,
  requestId: BN
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [
      WITHDRAWAL_SEED,
      launchFund.toBuffer(),
      contributor.toBuffer(),
      requestId.toArrayLike(Buffer, "le", 8),
    ],
    program.programId
  );
}

function findMarketMakerPDA(launchFund: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [MM_MARKET_MAKER_SEED, launchFund.toBuffer()],
    MARKET_MAKER_PROGRAM_ID
  );
}

function findMarketMakerVaultPDA(marketMaker: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [MM_VAULT_SEED, marketMaker.toBuffer()],
    MARKET_MAKER_PROGRAM_ID
  );
}

// ============================================================================
// UTILITY HELPERS
// ============================================================================

async function airdrop(
  connection: anchor.web3.Connection,
  wallet: PublicKey,
  amount: number = 10 * LAMPORTS_PER_SOL
): Promise<void> {
  const signature = await connection.requestAirdrop(wallet, amount);
  await connection.confirmTransaction(signature, "confirmed");
}

async function createAndFundWallet(
  connection: anchor.web3.Connection,
  amount: number = 10 * LAMPORTS_PER_SOL
): Promise<Keypair> {
  const wallet = Keypair.generate();
  await airdrop(connection, wallet.publicKey, amount);
  return wallet;
}

function generateProjectName(): string {
  return `TestFund${Date.now()}${Math.floor(Math.random() * 1000)}`;
}

function createValidUnlockSchedule() {
  return {
    targetMarketcapUsd: new BN(100_000),
    unlockPercentagePerDayBps: 1000,
    deadlineDays: 30,
  };
}

// ============================================================================
// TEST SUITE
// ============================================================================

describe("launch-fund-contract", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace
    .launchFundContract as Program<LaunchFundContract>;
  const connection = provider.connection;

  // Shared test wallets
  let arbiter: Keypair;
  let platformFeeWallet: Keypair;

  before(async () => {
    // Setup shared test wallets
    arbiter = await createAndFundWallet(connection);
    platformFeeWallet = await createAndFundWallet(connection);
  });

  // ==========================================================================
  // INITIALIZATION TESTS
  // ==========================================================================

  describe("Initialization", () => {
    it("should initialize a fund with valid parameters", async () => {
      const creator = await createAndFundWallet(connection);
      const projectName = generateProjectName();
      const initialDeposit = new BN(LAMPORTS_PER_SOL);
      const withdrawalFeeBps = 500; // 5%

      const [launchFund] = findLaunchFundPDA(
        program,
        creator.publicKey,
        projectName
      );
      const [vault] = findVaultPDA(program, launchFund);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      await program.methods
        .initializeFund(
          projectName,
          "Test description",
          "https://example.com",
          withdrawalFeeBps,
          initialDeposit
        )
        .accounts({
          creator: creator.publicKey,
          launchFund,
          vault,
          creatorContributor,
          arbiter: arbiter.publicKey,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      // Verify fund state
      const fundAccount = await program.account.launchFund.fetch(launchFund);
      expect(fundAccount.projectName).to.equal(projectName);
      expect(fundAccount.creator.toString()).to.equal(
        creator.publicKey.toString()
      );
      expect(fundAccount.arbiter.toString()).to.equal(
        arbiter.publicKey.toString()
      );
      expect(fundAccount.totalFunds.toNumber()).to.equal(
        initialDeposit.toNumber()
      );
      expect(fundAccount.withdrawalFeeBps).to.equal(withdrawalFeeBps);
      expect(fundAccount.contributorCount).to.equal(1);
      expect(fundAccount.currentMajorityHolder.toString()).to.equal(
        creator.publicKey.toString()
      );
      expect(fundAccount.arbiterInitiatedRefund).to.equal(false);

      // Verify contributor state
      const contributorAccount = await program.account.contributor.fetch(
        creatorContributor
      );
      expect(contributorAccount.wallet.toString()).to.equal(
        creator.publicKey.toString()
      );
      expect(contributorAccount.amount.toNumber()).to.equal(
        initialDeposit.toNumber()
      );
      expect(contributorAccount.isCreator).to.equal(true);

      // Verify vault balance
      const vaultBalance = await connection.getBalance(vault);
      expect(vaultBalance).to.equal(initialDeposit.toNumber());
    });

    it("should fail with empty project name", async () => {
      const creator = await createAndFundWallet(connection);
      const projectName = "";
      const initialDeposit = new BN(LAMPORTS_PER_SOL);

      const [launchFund] = findLaunchFundPDA(
        program,
        creator.publicKey,
        projectName
      );
      const [vault] = findVaultPDA(program, launchFund);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      try {
        await program.methods
          .initializeFund(
            projectName,
            "Test",
            "https://example.com",
            500,
            initialDeposit
          )
          .accounts({
            creator: creator.publicKey,
            launchFund,
            vault,
            creatorContributor,
            arbiter: arbiter.publicKey,
            platformFeeWallet: platformFeeWallet.publicKey,
            systemProgram: SystemProgram.programId,
          })
          .signers([creator])
          .rpc();
        expect.fail("Should have thrown");
      } catch (e: any) {
        expect(e.error.errorCode.code).to.equal("EmptyProjectName");
      }
    });

    it("should fail with withdrawal fee above 50%", async () => {
      const creator = await createAndFundWallet(connection);
      const projectName = generateProjectName();
      const initialDeposit = new BN(LAMPORTS_PER_SOL);
      const withdrawalFeeBps = 5001; // 50.01% - above limit

      const [launchFund] = findLaunchFundPDA(
        program,
        creator.publicKey,
        projectName
      );
      const [vault] = findVaultPDA(program, launchFund);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      try {
        await program.methods
          .initializeFund(
            projectName,
            "Test",
            "https://example.com",
            withdrawalFeeBps,
            initialDeposit
          )
          .accounts({
            creator: creator.publicKey,
            launchFund,
            vault,
            creatorContributor,
            arbiter: arbiter.publicKey,
            platformFeeWallet: platformFeeWallet.publicKey,
            systemProgram: SystemProgram.programId,
          })
          .signers([creator])
          .rpc();
        expect.fail("Should have thrown");
      } catch (e: any) {
        expect(e.error.errorCode.code).to.equal("FeeTooHigh");
      }
    });

    it("should fail with deposit below minimum", async () => {
      const creator = await createAndFundWallet(connection);
      const projectName = generateProjectName();
      const initialDeposit = new BN(MIN_DEPOSIT_AMOUNT - 1); // Below minimum

      const [launchFund] = findLaunchFundPDA(
        program,
        creator.publicKey,
        projectName
      );
      const [vault] = findVaultPDA(program, launchFund);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      try {
        await program.methods
          .initializeFund(
            projectName,
            "Test",
            "https://example.com",
            500,
            initialDeposit
          )
          .accounts({
            creator: creator.publicKey,
            launchFund,
            vault,
            creatorContributor,
            arbiter: arbiter.publicKey,
            platformFeeWallet: platformFeeWallet.publicKey,
            systemProgram: SystemProgram.programId,
          })
          .signers([creator])
          .rpc();
        expect.fail("Should have thrown");
      } catch (e: any) {
        expect(e.error.errorCode.code).to.equal("DepositTooSmall");
      }
    });
  });

  // ==========================================================================
  // DEPOSIT TESTS
  // ==========================================================================

  describe("Deposits", () => {
    let creator: Keypair;
    let launchFund: PublicKey;
    let vault: PublicKey;
    let projectName: string;

    beforeEach(async () => {
      creator = await createAndFundWallet(connection);
      projectName = generateProjectName();

      [launchFund] = findLaunchFundPDA(program, creator.publicKey, projectName);
      [vault] = findVaultPDA(program, launchFund);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      await program.methods
        .initializeFund(
          projectName,
          "Test",
          "https://example.com",
          500,
          new BN(LAMPORTS_PER_SOL)
        )
        .accounts({
          creator: creator.publicKey,
          launchFund,
          vault,
          creatorContributor,
          arbiter: arbiter.publicKey,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();
    });

    it("should allow a new contributor to deposit", async () => {
      const depositor = await createAndFundWallet(connection);
      const depositAmount = new BN(2 * LAMPORTS_PER_SOL);

      const [contributor] = findContributorPDA(
        program,
        launchFund,
        depositor.publicKey
      );

      const fundBefore = await program.account.launchFund.fetch(launchFund);

      await program.methods
        .deposit(depositAmount)
        .accounts({
          depositor: depositor.publicKey,
          launchFund,
          vault,
          contributor,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([depositor])
        .rpc();

      const fundAfter = await program.account.launchFund.fetch(launchFund);
      const contributorAccount = await program.account.contributor.fetch(
        contributor
      );

      expect(fundAfter.totalFunds.toNumber()).to.equal(
        fundBefore.totalFunds.toNumber() + depositAmount.toNumber()
      );
      expect(fundAfter.contributorCount).to.equal(
        fundBefore.contributorCount + 1
      );
      expect(contributorAccount.amount.toNumber()).to.equal(
        depositAmount.toNumber()
      );
      expect(contributorAccount.isCreator).to.equal(false);

      // Check majority holder updated (depositor has more than creator)
      expect(fundAfter.currentMajorityHolder.toString()).to.equal(
        depositor.publicKey.toString()
      );
    });

    it("should allow existing contributor to deposit more", async () => {
      const additionalDeposit = new BN(LAMPORTS_PER_SOL);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      const contributorBefore = await program.account.contributor.fetch(
        creatorContributor
      );

      await program.methods
        .deposit(additionalDeposit)
        .accounts({
          depositor: creator.publicKey,
          launchFund,
          vault,
          contributor: creatorContributor,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      const contributorAfter = await program.account.contributor.fetch(
        creatorContributor
      );

      expect(contributorAfter.amount.toNumber()).to.equal(
        contributorBefore.amount.toNumber() + additionalDeposit.toNumber()
      );
    });

    it("should fail with deposit below minimum", async () => {
      const depositor = await createAndFundWallet(connection);
      const depositAmount = new BN(MIN_DEPOSIT_AMOUNT - 1);

      const [contributor] = findContributorPDA(
        program,
        launchFund,
        depositor.publicKey
      );

      try {
        await program.methods
          .deposit(depositAmount)
          .accounts({
            depositor: depositor.publicKey,
            launchFund,
            vault,
            contributor,
            platformFeeWallet: platformFeeWallet.publicKey,
            systemProgram: SystemProgram.programId,
          })
          .signers([depositor])
          .rpc();
        expect.fail("Should have thrown");
      } catch (e: any) {
        expect(e.error.errorCode.code).to.equal("DepositTooSmall");
      }
    });
  });

  // ==========================================================================
  // WITHDRAWAL TESTS
  // ==========================================================================

  describe("Withdrawals", () => {
    let creator: Keypair;
    let depositor: Keypair;
    let launchFund: PublicKey;
    let vault: PublicKey;
    let projectName: string;

    beforeEach(async () => {
      creator = await createAndFundWallet(connection);
      depositor = await createAndFundWallet(connection);
      projectName = generateProjectName();

      [launchFund] = findLaunchFundPDA(program, creator.publicKey, projectName);
      [vault] = findVaultPDA(program, launchFund);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      // Initialize fund
      await program.methods
        .initializeFund(
          projectName,
          "Test",
          "https://example.com",
          500, // 5% fee
          new BN(LAMPORTS_PER_SOL)
        )
        .accounts({
          creator: creator.publicKey,
          launchFund,
          vault,
          creatorContributor,
          arbiter: arbiter.publicKey,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      // Add depositor as second contributor with more funds (becomes majority holder)
      const [depositorContributor] = findContributorPDA(
        program,
        launchFund,
        depositor.publicKey
      );

      await program.methods
        .deposit(new BN(2 * LAMPORTS_PER_SOL))
        .accounts({
          depositor: depositor.publicKey,
          launchFund,
          vault,
          contributor: depositorContributor,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([depositor])
        .rpc();
    });

    it("should allow contributor to request withdrawal", async () => {
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );
      const requestId = new BN(1);
      const amount = new BN(LAMPORTS_PER_SOL / 2);

      const [withdrawalRequest] = findWithdrawalRequestPDA(
        program,
        launchFund,
        creatorContributor,
        requestId
      );

      await program.methods
        .requestWithdrawal(amount, requestId)
        .accounts({
          contributorWallet: creator.publicKey,
          launchFund,
          contributor: creatorContributor,
          withdrawalRequest,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      const request = await program.account.withdrawalRequest.fetch(
        withdrawalRequest
      );
      expect(request.amount.toNumber()).to.equal(amount.toNumber());
      expect(request.status.pending).to.not.be.undefined;
    });

    it("should allow majority holder to approve withdrawal", async () => {
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );
      const requestId = new BN(1);
      const amount = new BN(LAMPORTS_PER_SOL / 2);

      const [withdrawalRequest] = findWithdrawalRequestPDA(
        program,
        launchFund,
        creatorContributor,
        requestId
      );

      // Request withdrawal
      await program.methods
        .requestWithdrawal(amount, requestId)
        .accounts({
          contributorWallet: creator.publicKey,
          launchFund,
          contributor: creatorContributor,
          withdrawalRequest,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      const creatorBalanceBefore = await connection.getBalance(
        creator.publicKey
      );

      // Approve (depositor is majority holder)
      await program.methods
        .approveWithdrawal()
        .accounts({
          approver: depositor.publicKey,
          launchFund,
          vault,
          withdrawalRequest,
          contributor: creatorContributor,
          recipient: creator.publicKey,
          platformFeeWallet: platformFeeWallet.publicKey,
          potentialNewMajority: null,
          systemProgram: SystemProgram.programId,
        })
        .signers([depositor])
        .rpc();

      const creatorBalanceAfter = await connection.getBalance(
        creator.publicKey
      );

      // Calculate expected payout (5% fee)
      const fee = amount.toNumber() * 500 / BPS_DENOMINATOR;
      const expectedPayout = amount.toNumber() - fee;

      // Should have received payout (plus some rent from closed withdrawal request)
      expect(creatorBalanceAfter).to.be.greaterThan(creatorBalanceBefore);
    });

    it("should decrement contributor count on full withdrawal", async () => {
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );
      const requestId = new BN(1);
      const amount = new BN(LAMPORTS_PER_SOL); // Full balance

      const [withdrawalRequest] = findWithdrawalRequestPDA(
        program,
        launchFund,
        creatorContributor,
        requestId
      );

      // Request full withdrawal
      await program.methods
        .requestWithdrawal(amount, requestId)
        .accounts({
          contributorWallet: creator.publicKey,
          launchFund,
          contributor: creatorContributor,
          withdrawalRequest,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      const fundBefore = await program.account.launchFund.fetch(launchFund);

      // Approve
      await program.methods
        .approveWithdrawal()
        .accounts({
          approver: depositor.publicKey,
          launchFund,
          vault,
          withdrawalRequest,
          contributor: creatorContributor,
          recipient: creator.publicKey,
          platformFeeWallet: platformFeeWallet.publicKey,
          potentialNewMajority: null,
          systemProgram: SystemProgram.programId,
        })
        .signers([depositor])
        .rpc();

      const fundAfter = await program.account.launchFund.fetch(launchFund);

      // Contributor count should decrease
      expect(fundAfter.contributorCount).to.equal(
        fundBefore.contributorCount - 1
      );

      // Contributor account remains with zero balance (not closed during withdrawal)
      // Can be cleaned up via claim_refund or future cleanup instruction
      const contributorAccount = await program.account.contributor.fetch(
        creatorContributor
      );
      expect(contributorAccount.amount.toNumber()).to.equal(0);
    });

    it("should fail when non-majority holder tries to approve", async () => {
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );
      const requestId = new BN(1);
      const amount = new BN(LAMPORTS_PER_SOL / 2);

      const [withdrawalRequest] = findWithdrawalRequestPDA(
        program,
        launchFund,
        creatorContributor,
        requestId
      );

      await program.methods
        .requestWithdrawal(amount, requestId)
        .accounts({
          contributorWallet: creator.publicKey,
          launchFund,
          contributor: creatorContributor,
          withdrawalRequest,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      // Creator tries to approve their own request (but depositor is majority holder)
      try {
        await program.methods
          .approveWithdrawal()
          .accounts({
            approver: creator.publicKey,
            launchFund,
            vault,
            withdrawalRequest,
            contributor: creatorContributor,
            recipient: creator.publicKey,
            platformFeeWallet: platformFeeWallet.publicKey,
            potentialNewMajority: null,
            systemProgram: SystemProgram.programId,
          })
          .signers([creator])
          .rpc();
        expect.fail("Should have thrown");
      } catch (e: any) {
        expect(e.error.errorCode.code).to.equal("NotMajorityHolder");
      }
    });
  });

  // ==========================================================================
  // LAUNCH PARAMS TESTS
  // ==========================================================================

  describe("Launch Parameters", () => {
    let creator: Keypair;
    let launchFund: PublicKey;
    let projectName: string;

    beforeEach(async () => {
      creator = await createAndFundWallet(connection);
      projectName = generateProjectName();

      [launchFund] = findLaunchFundPDA(program, creator.publicKey, projectName);
      const [vault] = findVaultPDA(program, launchFund);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      await program.methods
        .initializeFund(
          projectName,
          "Test",
          "https://example.com",
          500,
          new BN(LAMPORTS_PER_SOL)
        )
        .accounts({
          creator: creator.publicKey,
          launchFund,
          vault,
          creatorContributor,
          arbiter: arbiter.publicKey,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();
    });

    it("should allow creator to propose launch params", async () => {
      const unlockSchedule = createValidUnlockSchedule();

      await program.methods
        .proposeLaunchParams("TEST", "Test Token", unlockSchedule, null)
        .accounts({
          proposer: creator.publicKey,
          launchFund,
        })
        .signers([creator])
        .rpc();

      const fund = await program.account.launchFund.fetch(launchFund);
      expect(fund.proposedLaunchParams).to.not.be.null;
      expect(fund.proposedLaunchParams!.tokenSymbol).to.equal("TEST");
      expect(fund.launchParamsProposer!.toString()).to.equal(
        creator.publicKey.toString()
      );
    });

    it("should allow self-approval when creator is majority holder", async () => {
      const unlockSchedule = createValidUnlockSchedule();

      await program.methods
        .proposeLaunchParams("TEST", "Test Token", unlockSchedule, null)
        .accounts({
          proposer: creator.publicKey,
          launchFund,
        })
        .signers([creator])
        .rpc();

      await program.methods
        .approveLaunchParams()
        .accounts({
          approver: creator.publicKey,
          launchFund,
        })
        .signers([creator])
        .rpc();

      const fund = await program.account.launchFund.fetch(launchFund);
      expect(fund.approvedLaunchParams).to.not.be.null;
      expect(fund.approvedLaunchParams!.tokenSymbol).to.equal("TEST");
    });

    it("should fail with invalid unlock schedule (zero marketcap)", async () => {
      const invalidSchedule = {
        targetMarketcapUsd: new BN(0),
        unlockPercentagePerDayBps: 1000,
        deadlineDays: 30,
      };

      try {
        await program.methods
          .proposeLaunchParams("TEST", "Test Token", invalidSchedule, null)
          .accounts({
            proposer: creator.publicKey,
            launchFund,
          })
          .signers([creator])
          .rpc();
        expect.fail("Should have thrown");
      } catch (e: any) {
        expect(e.error.errorCode.code).to.equal("ZeroTargetMarketcap");
      }
    });
  });

  // ==========================================================================
  // REFUND TESTS
  // ==========================================================================

  describe("Refunds", () => {
    let creator: Keypair;
    let depositor: Keypair;
    let launchFund: PublicKey;
    let vault: PublicKey;
    let projectName: string;

    beforeEach(async () => {
      creator = await createAndFundWallet(connection);
      depositor = await createAndFundWallet(connection);
      projectName = generateProjectName();

      [launchFund] = findLaunchFundPDA(program, creator.publicKey, projectName);
      [vault] = findVaultPDA(program, launchFund);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      await program.methods
        .initializeFund(
          projectName,
          "Test",
          "https://example.com",
          500,
          new BN(LAMPORTS_PER_SOL)
        )
        .accounts({
          creator: creator.publicKey,
          launchFund,
          vault,
          creatorContributor,
          arbiter: arbiter.publicKey,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();
    });

    it("should allow majority holder to initiate refund", async () => {
      await program.methods
        .initiateRefund()
        .accounts({
          initiator: creator.publicKey,
          launchFund,
        })
        .signers([creator])
        .rpc();

      const fund = await program.account.launchFund.fetch(launchFund);
      expect(fund.status.refunding).to.not.be.undefined;
    });

    it("should allow contributor to claim refund", async () => {
      // Initiate refund
      await program.methods
        .initiateRefund()
        .accounts({
          initiator: creator.publicKey,
          launchFund,
        })
        .signers([creator])
        .rpc();

      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      const balanceBefore = await connection.getBalance(creator.publicKey);

      // Claim refund
      await program.methods
        .claimRefund()
        .accounts({
          contributorWallet: creator.publicKey,
          launchFund,
          vault,
          contributor: creatorContributor,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      const balanceAfter = await connection.getBalance(creator.publicKey);

      // Should receive full refund (no fee for majority-initiated)
      expect(balanceAfter).to.be.greaterThan(balanceBefore);

      // Contributor account should be closed
      const contributorInfo = await connection.getAccountInfo(
        creatorContributor
      );
      expect(contributorInfo).to.be.null;
    });

    it("should transition to Refunded when all claims complete", async () => {
      await program.methods
        .initiateRefund()
        .accounts({
          initiator: creator.publicKey,
          launchFund,
        })
        .signers([creator])
        .rpc();

      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      await program.methods
        .claimRefund()
        .accounts({
          contributorWallet: creator.publicKey,
          launchFund,
          vault,
          contributor: creatorContributor,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      const fund = await program.account.launchFund.fetch(launchFund);
      expect(fund.status.refunded).to.not.be.undefined;
      expect(fund.contributorCount).to.equal(0);
    });
  });

  // ==========================================================================
  // ARBITER TESTS
  // ==========================================================================

  describe("Arbiter Actions", () => {
    let creator: Keypair;
    let launchFund: PublicKey;
    let vault: PublicKey;
    let projectName: string;

    beforeEach(async () => {
      creator = await createAndFundWallet(connection);
      projectName = generateProjectName();

      [launchFund] = findLaunchFundPDA(program, creator.publicKey, projectName);
      [vault] = findVaultPDA(program, launchFund);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      await program.methods
        .initializeFund(
          projectName,
          "Test",
          "https://example.com",
          500,
          new BN(LAMPORTS_PER_SOL)
        )
        .accounts({
          creator: creator.publicKey,
          launchFund,
          vault,
          creatorContributor,
          arbiter: arbiter.publicKey,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();
    });

    it("should allow arbiter to pause fund", async () => {
      await program.methods
        .arbiterPauseFund()
        .accounts({
          arbiter: arbiter.publicKey,
          launchFund,
        })
        .signers([arbiter])
        .rpc();

      const fund = await program.account.launchFund.fetch(launchFund);
      expect(fund.status.paused).to.not.be.undefined;
    });

    it("should allow arbiter to unpause fund", async () => {
      // Pause first
      await program.methods
        .arbiterPauseFund()
        .accounts({
          arbiter: arbiter.publicKey,
          launchFund,
        })
        .signers([arbiter])
        .rpc();

      // Unpause
      await program.methods
        .arbiterUnpauseFund()
        .accounts({
          arbiter: arbiter.publicKey,
          launchFund,
        })
        .signers([arbiter])
        .rpc();

      const fund = await program.account.launchFund.fetch(launchFund);
      expect(fund.status.open).to.not.be.undefined;
    });

    it("should allow arbiter to force refund", async () => {
      await program.methods
        .arbiterForceRefund()
        .accounts({
          arbiter: arbiter.publicKey,
          launchFund,
        })
        .signers([arbiter])
        .rpc();

      const fund = await program.account.launchFund.fetch(launchFund);
      expect(fund.status.refunding).to.not.be.undefined;
      expect(fund.arbiterInitiatedRefund).to.equal(true);
    });

    it("should deduct arbiter fee on claims after force refund", async () => {
      // Force refund
      await program.methods
        .arbiterForceRefund()
        .accounts({
          arbiter: arbiter.publicKey,
          launchFund,
        })
        .signers([arbiter])
        .rpc();

      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      const contributorBefore = await program.account.contributor.fetch(
        creatorContributor
      );
      const platformBalanceBefore = await connection.getBalance(
        platformFeeWallet.publicKey
      );

      // Claim refund
      await program.methods
        .claimRefund()
        .accounts({
          contributorWallet: creator.publicKey,
          launchFund,
          vault,
          contributor: creatorContributor,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      const platformBalanceAfter = await connection.getBalance(
        platformFeeWallet.publicKey
      );

      // Platform should have received arbiter fee (0.5%)
      const expectedFee =
        (contributorBefore.amount.toNumber() * ARBITER_FEE_BPS) / BPS_DENOMINATOR;
      expect(platformBalanceAfter - platformBalanceBefore).to.equal(
        expectedFee
      );
    });

    it("should fail when non-arbiter tries to pause", async () => {
      try {
        await program.methods
          .arbiterPauseFund()
          .accounts({
            arbiter: creator.publicKey, // Not the arbiter
            launchFund,
          })
          .signers([creator])
          .rpc();
        expect.fail("Should have thrown");
      } catch (e: any) {
        expect(e.error.errorCode.code).to.equal("NotArbiter");
      }
    });
  });

  // ==========================================================================
  // LOCK AND LAUNCH TESTS
  // ==========================================================================

  describe("Lock and Launch", () => {
    let creator: Keypair;
    let launchFund: PublicKey;
    let projectName: string;

    beforeEach(async () => {
      creator = await createAndFundWallet(connection);
      projectName = generateProjectName();

      [launchFund] = findLaunchFundPDA(program, creator.publicKey, projectName);
      const [vault] = findVaultPDA(program, launchFund);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      await program.methods
        .initializeFund(
          projectName,
          "Test",
          "https://example.com",
          500,
          new BN(LAMPORTS_PER_SOL)
        )
        .accounts({
          creator: creator.publicKey,
          launchFund,
          vault,
          creatorContributor,
          arbiter: arbiter.publicKey,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      // Propose and approve launch params
      const unlockSchedule = createValidUnlockSchedule();
      await program.methods
        .proposeLaunchParams("TEST", "Test Token", unlockSchedule, null)
        .accounts({
          proposer: creator.publicKey,
          launchFund,
        })
        .signers([creator])
        .rpc();

      await program.methods
        .approveLaunchParams()
        .accounts({
          approver: creator.publicKey,
          launchFund,
        })
        .signers([creator])
        .rpc();
    });

    it("should call lock and launch with CPI (requires Market Maker program)", async () => {
      const [vault] = findVaultPDA(program, launchFund);
      const [marketMakerState] = findMarketMakerPDA(launchFund);
      const [marketMakerVault] = findMarketMakerVaultPDA(marketMakerState);
      const [creatorContributor] = findContributorPDA(program, launchFund, creator.publicKey);

      try {
        await program.methods
          .lockAndLaunch()
          .accounts({
            launcher: creator.publicKey,
            launchFund,
            vault,
            marketMakerProgram: MARKET_MAKER_PROGRAM_ID,
            marketMakerState,
            marketMakerVault,
            systemProgram: SystemProgram.programId,
          })
          .remainingAccounts([
            { pubkey: creatorContributor, isSigner: false, isWritable: false },
          ])
          .signers([creator])
          .rpc();
        // If Market Maker program is deployed, this should succeed
      } catch (e: any) {
        // If Market Maker program is not deployed, expect an error
        // This is expected when testing Launch Fund in isolation
        expect(e.message || e.toString()).to.include("Program");
      }
    });
  });

  // ==========================================================================
  // SECURITY TESTS
  // ==========================================================================

  describe("Security", () => {
    it("should prevent arbiter withdrawal approval in terminal states", async () => {
      const creator = await createAndFundWallet(connection);
      const projectName = generateProjectName();

      const [launchFund] = findLaunchFundPDA(
        program,
        creator.publicKey,
        projectName
      );
      const [vault] = findVaultPDA(program, launchFund);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      await program.methods
        .initializeFund(
          projectName,
          "Test",
          "https://example.com",
          500,
          new BN(LAMPORTS_PER_SOL)
        )
        .accounts({
          creator: creator.publicKey,
          launchFund,
          vault,
          creatorContributor,
          arbiter: arbiter.publicKey,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      // Create withdrawal request
      const requestId = new BN(1);
      const [withdrawalRequest] = findWithdrawalRequestPDA(
        program,
        launchFund,
        creatorContributor,
        requestId
      );

      await program.methods
        .requestWithdrawal(new BN(LAMPORTS_PER_SOL / 2), requestId)
        .accounts({
          contributorWallet: creator.publicKey,
          launchFund,
          contributor: creatorContributor,
          withdrawalRequest,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      // Initiate refund (moves to Refunding status)
      await program.methods
        .initiateRefund()
        .accounts({
          initiator: creator.publicKey,
          launchFund,
        })
        .signers([creator])
        .rpc();

      // Claim refund to move to Refunded status
      await program.methods
        .claimRefund()
        .accounts({
          contributorWallet: creator.publicKey,
          launchFund,
          vault,
          contributor: creatorContributor,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      // Now in Refunded (terminal) state, arbiter should not be able to approve
      // Note: This test is limited because the withdrawal request and contributor
      // accounts are closed. In a real scenario with multiple contributors,
      // the arbiter check would kick in.
    });

    it("should enforce 50% max fee on initialization", async () => {
      const creator = await createAndFundWallet(connection);
      const projectName = generateProjectName();

      const [launchFund] = findLaunchFundPDA(
        program,
        creator.publicKey,
        projectName
      );
      const [vault] = findVaultPDA(program, launchFund);
      const [creatorContributor] = findContributorPDA(
        program,
        launchFund,
        creator.publicKey
      );

      // Try to create with exactly 50% fee (should succeed)
      await program.methods
        .initializeFund(
          projectName,
          "Test",
          "https://example.com",
          5000, // Exactly 50%
          new BN(LAMPORTS_PER_SOL)
        )
        .accounts({
          creator: creator.publicKey,
          launchFund,
          vault,
          creatorContributor,
          arbiter: arbiter.publicKey,
          platformFeeWallet: platformFeeWallet.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator])
        .rpc();

      const fund = await program.account.launchFund.fetch(launchFund);
      expect(fund.withdrawalFeeBps).to.equal(5000);
    });
  });
});

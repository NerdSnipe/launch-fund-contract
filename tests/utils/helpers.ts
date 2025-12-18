import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey, Keypair, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { LaunchFundContract } from "../../target/types/launch_fund_contract";

// ============================================================================
// CONSTANTS
// ============================================================================

export const LAUNCH_FUND_SEED = Buffer.from("launch_fund");
export const VAULT_SEED = Buffer.from("vault");
export const CONTRIBUTOR_SEED = Buffer.from("contributor");
export const WITHDRAWAL_SEED = Buffer.from("withdrawal");

// ============================================================================
// PDA HELPERS
// ============================================================================

export function findLaunchFundPDA(
  program: Program<LaunchFundContract>,
  creator: PublicKey,
  projectName: string
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [LAUNCH_FUND_SEED, creator.toBuffer(), Buffer.from(projectName)],
    program.programId
  );
}

export function findVaultPDA(
  program: Program<LaunchFundContract>,
  launchFund: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [VAULT_SEED, launchFund.toBuffer()],
    program.programId
  );
}

export function findContributorPDA(
  program: Program<LaunchFundContract>,
  launchFund: PublicKey,
  wallet: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [CONTRIBUTOR_SEED, launchFund.toBuffer(), wallet.toBuffer()],
    program.programId
  );
}

export function findWithdrawalRequestPDA(
  program: Program<LaunchFundContract>,
  launchFund: PublicKey,
  contributor: PublicKey,
  requestId: anchor.BN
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

// ============================================================================
// ACCOUNT HELPERS
// ============================================================================

export async function airdrop(
  connection: anchor.web3.Connection,
  wallet: PublicKey,
  amount: number = 10 * LAMPORTS_PER_SOL
): Promise<void> {
  const signature = await connection.requestAirdrop(wallet, amount);
  await connection.confirmTransaction(signature, "confirmed");
}

export async function createAndFundWallet(
  connection: anchor.web3.Connection,
  amount: number = 10 * LAMPORTS_PER_SOL
): Promise<Keypair> {
  const wallet = Keypair.generate();
  await airdrop(connection, wallet.publicKey, amount);
  return wallet;
}

export async function getBalance(
  connection: anchor.web3.Connection,
  wallet: PublicKey
): Promise<number> {
  return connection.getBalance(wallet);
}

// ============================================================================
// FUND INITIALIZATION HELPER
// ============================================================================

export interface InitializeFundParams {
  program: Program<LaunchFundContract>;
  creator: Keypair;
  arbiter: PublicKey;
  platformFeeWallet: PublicKey;
  projectName: string;
  description?: string;
  platformUrl?: string;
  withdrawalFeeBps?: number;
  initialDeposit: anchor.BN;
}

export interface InitializeFundResult {
  launchFund: PublicKey;
  vault: PublicKey;
  creatorContributor: PublicKey;
  tx: string;
}

export async function initializeFund(
  params: InitializeFundParams
): Promise<InitializeFundResult> {
  const {
    program,
    creator,
    arbiter,
    platformFeeWallet,
    projectName,
    description = "Test fund description",
    platformUrl = "https://example.com/fund",
    withdrawalFeeBps = 500, // 5%
    initialDeposit,
  } = params;

  const [launchFund] = findLaunchFundPDA(program, creator.publicKey, projectName);
  const [vault] = findVaultPDA(program, launchFund);
  const [creatorContributor] = findContributorPDA(
    program,
    launchFund,
    creator.publicKey
  );

  const tx = await program.methods
    .initializeFund(
      projectName,
      description,
      platformUrl,
      withdrawalFeeBps,
      initialDeposit
    )
    .accounts({
      creator: creator.publicKey,
      launchFund,
      vault,
      creatorContributor,
      arbiter,
      platformFeeWallet,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .signers([creator])
    .rpc();

  return { launchFund, vault, creatorContributor, tx };
}

// ============================================================================
// DEPOSIT HELPER
// ============================================================================

export interface DepositParams {
  program: Program<LaunchFundContract>;
  depositor: Keypair;
  launchFund: PublicKey;
  amount: anchor.BN;
}

export async function deposit(params: DepositParams): Promise<string> {
  const { program, depositor, launchFund, amount } = params;

  const [vault] = findVaultPDA(program, launchFund);
  const [contributor] = findContributorPDA(
    program,
    launchFund,
    depositor.publicKey
  );

  // Fetch launch fund to get platform_fee_wallet
  const fundAccount = await program.account.launchFund.fetch(launchFund);

  return program.methods
    .deposit(amount)
    .accounts({
      depositor: depositor.publicKey,
      launchFund,
      vault,
      contributor,
      platformFeeWallet: fundAccount.platformFeeWallet,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .signers([depositor])
    .rpc();
}

// ============================================================================
// WITHDRAWAL HELPERS
// ============================================================================

export interface RequestWithdrawalParams {
  program: Program<LaunchFundContract>;
  contributorWallet: Keypair;
  launchFund: PublicKey;
  amount: anchor.BN;
  requestId: anchor.BN;
}

export async function requestWithdrawal(
  params: RequestWithdrawalParams
): Promise<{ withdrawalRequest: PublicKey; tx: string }> {
  const { program, contributorWallet, launchFund, amount, requestId } = params;

  const [contributor] = findContributorPDA(
    program,
    launchFund,
    contributorWallet.publicKey
  );
  const [withdrawalRequest] = findWithdrawalRequestPDA(
    program,
    launchFund,
    contributor,
    requestId
  );

  const tx = await program.methods
    .requestWithdrawal(amount, requestId)
    .accounts({
      contributorWallet: contributorWallet.publicKey,
      launchFund,
      contributor,
      withdrawalRequest,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .signers([contributorWallet])
    .rpc();

  return { withdrawalRequest, tx };
}

export interface ApproveWithdrawalParams {
  program: Program<LaunchFundContract>;
  approver: Keypair;
  launchFund: PublicKey;
  withdrawalRequest: PublicKey;
  contributorWallet: PublicKey;
  platformFeeWallet: PublicKey;
  potentialNewMajority?: PublicKey;
}

export async function approveWithdrawal(
  params: ApproveWithdrawalParams
): Promise<string> {
  const {
    program,
    approver,
    launchFund,
    withdrawalRequest,
    contributorWallet,
    platformFeeWallet,
    potentialNewMajority,
  } = params;

  const [vault] = findVaultPDA(program, launchFund);
  const [contributor] = findContributorPDA(program, launchFund, contributorWallet);

  return program.methods
    .approveWithdrawal()
    .accounts({
      approver: approver.publicKey,
      launchFund,
      vault,
      withdrawalRequest,
      contributor,
      recipient: contributorWallet,
      platformFeeWallet,
      potentialNewMajority: potentialNewMajority || null,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .signers([approver])
    .rpc();
}

// ============================================================================
// LAUNCH PARAMS HELPERS
// ============================================================================

export interface UnlockSchedule {
  targetMarketcapUsd: anchor.BN;
  unlockPercentagePerDayBps: number;
  deadlineDays: number;
}

export interface ProposeLaunchParamsParams {
  program: Program<LaunchFundContract>;
  proposer: Keypair;
  launchFund: PublicKey;
  tokenSymbol: string;
  tokenName: string;
  unlockSchedule: UnlockSchedule;
  metadataUri?: string;
}

export async function proposeLaunchParams(
  params: ProposeLaunchParamsParams
): Promise<string> {
  const {
    program,
    proposer,
    launchFund,
    tokenSymbol,
    tokenName,
    unlockSchedule,
    metadataUri,
  } = params;

  return program.methods
    .proposeLaunchParams(
      tokenSymbol,
      tokenName,
      unlockSchedule,
      metadataUri || null
    )
    .accounts({
      proposer: proposer.publicKey,
      launchFund,
    })
    .signers([proposer])
    .rpc();
}

export async function approveLaunchParams(
  program: Program<LaunchFundContract>,
  approver: Keypair,
  launchFund: PublicKey
): Promise<string> {
  return program.methods
    .approveLaunchParams()
    .accounts({
      approver: approver.publicKey,
      launchFund,
    })
    .signers([approver])
    .rpc();
}

// ============================================================================
// REFUND HELPERS
// ============================================================================

export async function initiateRefund(
  program: Program<LaunchFundContract>,
  initiator: Keypair,
  launchFund: PublicKey
): Promise<string> {
  return program.methods
    .initiateRefund()
    .accounts({
      initiator: initiator.publicKey,
      launchFund,
    })
    .signers([initiator])
    .rpc();
}

export async function claimRefund(
  program: Program<LaunchFundContract>,
  contributorWallet: Keypair,
  launchFund: PublicKey
): Promise<string> {
  const [vault] = findVaultPDA(program, launchFund);
  const [contributor] = findContributorPDA(
    program,
    launchFund,
    contributorWallet.publicKey
  );

  return program.methods
    .claimRefund()
    .accounts({
      contributorWallet: contributorWallet.publicKey,
      launchFund,
      vault,
      contributor,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .signers([contributorWallet])
    .rpc();
}

// ============================================================================
// ARBITER HELPERS
// ============================================================================

export async function arbiterPauseFund(
  program: Program<LaunchFundContract>,
  arbiter: Keypair,
  launchFund: PublicKey
): Promise<string> {
  return program.methods
    .arbiterPauseFund()
    .accounts({
      arbiter: arbiter.publicKey,
      launchFund,
    })
    .signers([arbiter])
    .rpc();
}

export async function arbiterUnpauseFund(
  program: Program<LaunchFundContract>,
  arbiter: Keypair,
  launchFund: PublicKey
): Promise<string> {
  return program.methods
    .arbiterUnpauseFund()
    .accounts({
      arbiter: arbiter.publicKey,
      launchFund,
    })
    .signers([arbiter])
    .rpc();
}

export async function arbiterForceRefund(
  program: Program<LaunchFundContract>,
  arbiter: Keypair,
  launchFund: PublicKey
): Promise<string> {
  return program.methods
    .arbiterForceRefund()
    .accounts({
      arbiter: arbiter.publicKey,
      launchFund,
    })
    .signers([arbiter])
    .rpc();
}

// ============================================================================
// ASSERTION HELPERS
// ============================================================================

export function assertApproxEqual(
  actual: number | anchor.BN,
  expected: number | anchor.BN,
  tolerance: number = 0.01,
  message?: string
): void {
  const actualNum = typeof actual === "number" ? actual : actual.toNumber();
  const expectedNum = typeof expected === "number" ? expected : expected.toNumber();
  const diff = Math.abs(actualNum - expectedNum);
  const maxDiff = expectedNum * tolerance;

  if (diff > maxDiff) {
    throw new Error(
      message ||
        `Expected ${expectedNum} but got ${actualNum} (diff: ${diff}, max allowed: ${maxDiff})`
    );
  }
}

export function lamportsToSol(lamports: number | anchor.BN): number {
  const num = typeof lamports === "number" ? lamports : lamports.toNumber();
  return num / LAMPORTS_PER_SOL;
}

export function solToLamports(sol: number): anchor.BN {
  return new anchor.BN(sol * LAMPORTS_PER_SOL);
}

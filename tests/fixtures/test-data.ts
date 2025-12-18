import * as anchor from "@coral-xyz/anchor";
import BN from "bn.js";
import { LAMPORTS_PER_SOL } from "@solana/web3.js";

// ============================================================================
// TEST DATA CONSTANTS
// ============================================================================

export const TEST_PROJECT_NAME = "TestFund";
export const TEST_DESCRIPTION = "A test launch fund for unit testing";
export const TEST_PLATFORM_URL = "https://example.com/testfund";

// ============================================================================
// AMOUNTS
// ============================================================================

export const ONE_SOL = new BN(LAMPORTS_PER_SOL);
export const HALF_SOL = new BN(LAMPORTS_PER_SOL / 2);
export const QUARTER_SOL = new BN(LAMPORTS_PER_SOL / 4);
export const TENTH_SOL = new BN(LAMPORTS_PER_SOL / 10);

// Initial deposit amounts
export const INITIAL_DEPOSIT = ONE_SOL;
export const LARGE_DEPOSIT = new BN(5 * LAMPORTS_PER_SOL);
export const SMALL_DEPOSIT = QUARTER_SOL;

// ============================================================================
// FEE CONFIGURATION
// ============================================================================

export const DEFAULT_WITHDRAWAL_FEE_BPS = 500; // 5%
export const MAX_WITHDRAWAL_FEE_BPS = 10000; // 100%
export const ZERO_FEE_BPS = 0;
export const ARBITER_FEE_BPS = 50; // 0.5%
export const PLATFORM_FEE_SHARE_PERCENT = 60;

// Protocol fees
export const FUND_CREATION_FEE = new BN(20_000_000); // 0.02 SOL
export const CONTRIBUTOR_CREATION_FEE = new BN(2_000_000); // 0.002 SOL

// ============================================================================
// LAUNCH PARAMS TEST DATA
// ============================================================================

export const TEST_TOKEN_SYMBOL = "TEST";
export const TEST_TOKEN_NAME = "Test Token";
export const TEST_METADATA_URI = "https://example.com/token-metadata.json";

// ============================================================================
// MARKETCAP-BASED UNLOCK SCHEDULE
// ============================================================================
// New unlock schedule format:
// - targetMarketcapUsd: Target marketcap in USD
// - unlockPercentagePerDayBps: % of tokens unlocked per day after MC reached
// - deadlineDays: Fallback deadline (100% unlocks if MC not reached by then)
// ============================================================================

export interface UnlockSchedule {
  targetMarketcapUsd: BN;
  unlockPercentagePerDayBps: number;
  deadlineDays: number;
}

// Valid unlock schedule: $100k target, 10% per day, 30 day deadline
export function createValidUnlockSchedule(): UnlockSchedule {
  return {
    targetMarketcapUsd: new BN(100_000), // $100,000 target
    unlockPercentagePerDayBps: 1000,     // 10% per day (100% in 10 days)
    deadlineDays: 30,                     // 30 day fallback deadline
  };
}

// Invalid unlock schedule - zero target marketcap
export function createInvalidUnlockSchedule(): UnlockSchedule {
  return {
    targetMarketcapUsd: new BN(0),       // Invalid: zero marketcap
    unlockPercentagePerDayBps: 1000,
    deadlineDays: 30,
  };
}

// Invalid unlock schedule - zero unlock percentage
export function createZeroUnlockPercentageSchedule(): UnlockSchedule {
  return {
    targetMarketcapUsd: new BN(100_000),
    unlockPercentagePerDayBps: 0,        // Invalid: zero percentage
    deadlineDays: 30,
  };
}

// Invalid unlock schedule - zero deadline days
export function createZeroDeadlineDaysSchedule(): UnlockSchedule {
  return {
    targetMarketcapUsd: new BN(100_000),
    unlockPercentagePerDayBps: 1000,
    deadlineDays: 0,                      // Invalid: zero days
  };
}

// Fast unlock schedule: 100% per day (instant after MC confirmed)
export function createFastUnlockSchedule(): UnlockSchedule {
  return {
    targetMarketcapUsd: new BN(50_000),  // $50k target
    unlockPercentagePerDayBps: 10000,    // 100% per day (instant)
    deadlineDays: 7,                      // 7 day fallback
  };
}

// Long deadline schedule
export function createLongDeadlineSchedule(): UnlockSchedule {
  return {
    targetMarketcapUsd: new BN(1_000_000), // $1M target
    unlockPercentagePerDayBps: 500,        // 5% per day (100% in 20 days)
    deadlineDays: 365,                     // 1 year fallback
  };
}

// ============================================================================
// STRING LIMITS (for validation testing)
// ============================================================================

export const MAX_PROJECT_NAME_LEN = 32;
export const MAX_DESCRIPTION_LEN = 256;
export const MAX_PLATFORM_URL_LEN = 128;
export const MAX_TOKEN_SYMBOL_LEN = 10;
export const MAX_TOKEN_NAME_LEN = 32;
export const MAX_METADATA_URI_LEN = 128;

// Create strings that exceed limits
export const TOO_LONG_PROJECT_NAME = "A".repeat(MAX_PROJECT_NAME_LEN + 1);
export const TOO_LONG_DESCRIPTION = "A".repeat(MAX_DESCRIPTION_LEN + 1);
export const TOO_LONG_PLATFORM_URL = "https://" + "a".repeat(MAX_PLATFORM_URL_LEN);
export const TOO_LONG_TOKEN_SYMBOL = "A".repeat(MAX_TOKEN_SYMBOL_LEN + 1);
export const TOO_LONG_TOKEN_NAME = "A".repeat(MAX_TOKEN_NAME_LEN + 1);

// ============================================================================
// BPS DENOMINATOR
// ============================================================================

export const BPS_DENOMINATOR = 10000;

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/**
 * Calculate expected fee from withdrawal amount
 */
export function calculateWithdrawalFee(
  amount: BN,
  feeBps: number
): {
  totalFee: BN;
  platformFee: BN;
  fundFee: BN;
  payout: BN;
} {
  const totalFee = amount.muln(feeBps).divn(BPS_DENOMINATOR);
  const platformFee = totalFee.muln(PLATFORM_FEE_SHARE_PERCENT).divn(100);
  const fundFee = totalFee.sub(platformFee);
  const payout = amount.sub(totalFee);

  return { totalFee, platformFee, fundFee, payout };
}

/**
 * Calculate expected fee from arbiter-approved withdrawal
 */
export function calculateArbiterWithdrawalFee(
  amount: BN,
  feeBps: number
): {
  regularFee: BN;
  arbiterFee: BN;
  totalFee: BN;
  platformFee: BN;
  fundFee: BN;
  payout: BN;
} {
  const regularFee = amount.muln(feeBps).divn(BPS_DENOMINATOR);
  const arbiterFee = amount.muln(ARBITER_FEE_BPS).divn(BPS_DENOMINATOR);
  const totalFee = regularFee.add(arbiterFee);

  const platformShareOfRegular = regularFee
    .muln(PLATFORM_FEE_SHARE_PERCENT)
    .divn(100);
  const fundFee = regularFee.sub(platformShareOfRegular);
  const platformFee = platformShareOfRegular.add(arbiterFee);
  const payout = amount.sub(totalFee);

  return { regularFee, arbiterFee, totalFee, platformFee, fundFee, payout };
}

/**
 * Generate unique project names for parallel tests
 */
export function generateProjectName(prefix: string = "TestFund"): string {
  return `${prefix}${Date.now()}${Math.floor(Math.random() * 1000)}`;
}

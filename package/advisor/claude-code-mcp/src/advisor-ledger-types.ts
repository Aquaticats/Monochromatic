/**
 Public and internal types for the Claude Code advisor call ledger.

 @module
 */

import type { AdvisorUserPathOptions, } from './advisor-user-paths.ts';

//region Entry shapes

/**
 One call's ledger entry.

 The conversation and the advice never appear; sizes, counts and identifiers
 identify the call without carrying its content.
 */
export type AdvisorLedgerEntry = {
  /**
   Time the call finished, as an ISO 8601 timestamp.
   */
  readonly time: string;
  /**
   Calling session's id.
   */
  readonly sessionId: string;
  /**
   Calling tool call's id.
   */
  readonly toolCallId: string;
  /**
   Model that answered, absent when no model answered.
   */
  readonly model?: string;
  /**
   Why an earlier model did not answer, absent when none failed.
   */
  readonly fallbackReason?: string;
  /**
   Size of the serialized text in UTF-8 bytes.
   */
  readonly serializedTextBytes: number;
  /**
   Total tokens the call used, each attempt counted once.
   */
  readonly tokens: number;
  /**
   Wall-clock seconds the call took.
   */
  readonly seconds: number;
  /**
   How the call ended, such as `answered`, `input-too-large` or `cancelled`.
   */
  readonly outcome: string;
};

/**
 One call's entry passed to the writer, whose time defaults to now.
 */
export type AdvisorLedgerEntryInput = Omit<AdvisorLedgerEntry, 'time'> & {
  /**
   Time the call finished, defaulting to the moment of writing.
   */
  readonly time?: string;
};

/**
 Result of reading the call ledger.
 */
export type AdvisorLedgerRead = {
  /**
   Complete, valid entries in the order they were written.
   */
  readonly entries: readonly AdvisorLedgerEntry[];
  /**
   Whether an incomplete last line was skipped.
   */
  readonly skippedTornLastLine: boolean;
};

/**
 Writer options carrying one entry plus the owner's home and environment.
 */
export type AppendAdvisorLedgerEntryOptions = AdvisorUserPathOptions & {
  /**
   Call entry to append.
   */
  readonly entry: AdvisorLedgerEntryInput;
};

//endregion Entry shapes

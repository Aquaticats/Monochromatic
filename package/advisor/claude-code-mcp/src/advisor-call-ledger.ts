/**
 Appends one JSON line per advisor call to the owner's call ledger and reads it back.

 Every call appends one line under the owner's state folder holding the time,
 the calling session's id and the tool call's id, the model that answered and
 any fallback reason, the serialized text size in bytes, total tokens, seconds
 and how the call ended. It holds neither the conversation nor the advice.

 Writers run side by side without a lock: each opens the ledger in append mode
 and writes its whole line in one write. A process that dies mid-write leaves a
 torn last line, which the reader skips and reports, and the next writer starts
 its line on a fresh line so the earlier complete lines stay readable.

 @module
 */

export { AdvisorLedgerError, } from './advisor-ledger-error.ts';
export { readAdvisorLedger, } from './advisor-ledger-read.ts';
export { appendAdvisorLedgerEntry, } from './advisor-ledger-write.ts';
export type {
  AdvisorLedgerEntry,
  AdvisorLedgerEntryInput,
  AdvisorLedgerRead,
  AppendAdvisorLedgerEntryOptions,
} from './advisor-ledger-types.ts';

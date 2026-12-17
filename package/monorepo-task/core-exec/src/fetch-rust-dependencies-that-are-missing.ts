#!/usr/bin/env node

/**
 Fetches only the locked Rust dependencies whose Cargo-home markers show something is still missing.

 The task calls this file; it re-exports the judgment for tests and runs the fetch task when started directly.
 */

import { runFetchTask, } from './fetch-rust-dependencies-fetching.ts';

export {
  fetchDecision,
  readCargoHome,
  SUMMARY_CACHE_VERSION,
  summaryPathOf,
} from './fetch-rust-dependencies-judgment.ts';
export { runFetchTask, } from './fetch-rust-dependencies-fetching.ts';

if (import.meta.main)
  await runFetchTask();

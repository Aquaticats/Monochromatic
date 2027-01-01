/**
 The checks whose record step keeps a state token, the packages that are red, and how each joins its shards' tokens.

 Every reader and writer of that state asks here: the check chooser job's carry step, which must carry the token with
 a passed check or the next plan calls the record malformed and runs everything, and the record reader, which joins the
 parts of a sharded run.

 @module
 */

import { BROWSER_TESTS_CHECK_ID, } from './ci-push-checks-browser-tests-check.ts';
import {
  CLOSURE_RUST_CHECK_ID,
  mergeClosureRecordStates,
} from './ci-push-checks-closure-record-state.ts';
import { CONTAINER_TESTS_CHECK_ID, } from './ci-push-checks-container-tests-check.ts';
import { isContainerTaskAddress, } from './ci-push-checks-container-tests-targets.ts';
import { FUZZ_CHECK_ID, } from './ci-push-checks-fuzz-check.ts';
import { isFuzzTaskAddress, } from './ci-push-checks-fuzz-targets.ts';
import { GUARD_INSPECTIONS_CHECK_ID, } from './ci-push-checks-guard-inspections-cases.ts';
import { isGuardInspectionCaseToken, } from './ci-push-checks-guard-inspections-load.ts';
import { OXLINT_PACKAGES_CHECK_ID, } from './ci-push-checks-oxlint-record-state.ts';
import { PACKAGE_TESTS_CHECK_ID, } from './ci-push-checks-package-tests-check.ts';
import { mergePackageRecordStates, } from './ci-push-checks-per-package-record-state.ts';
import {
  isRustLintCrateFolder,
  RUST_LINT_CHECK_ID,
} from './ci-push-checks-rust-lint-check.ts';
import { RUST_TESTS_CHECK_ID, } from './ci-push-checks-rust-tests-check.ts';
import {
  WINDOWS_CRATE_TESTS_CHECK_ID,
  WINDOWS_FIREWALL_CHECK_ID,
} from './ci-push-checks-windows-crate-tests-groups.data.ts';

/**
 Joins one state token from every shard of a run into the token of the whole run.
 */
export type StateMerge = (request: { readonly states: readonly string[]; },) => string;

/**
 Each check that keeps a state, by its id, with how its shards' tokens join.
 */
export const STATE_MERGE_OF_CHECK: ReadonlyMap<string, StateMerge> = new Map<string, StateMerge>([
  [
    CLOSURE_RUST_CHECK_ID,
    mergeClosureRecordStates,
  ],
  [
    OXLINT_PACKAGES_CHECK_ID,
    mergePackageRecordStates,
  ],
  [
    PACKAGE_TESTS_CHECK_ID,
    mergePackageRecordStates,
  ],
  [
    BROWSER_TESTS_CHECK_ID,
    mergePackageRecordStates,
  ],
  [
    RUST_LINT_CHECK_ID,
    function mergeRustLintRecordStates({ states, }: { readonly states: readonly string[]; },): string {
      return mergePackageRecordStates({
        states,
        isFolder: isRustLintCrateFolder,
      },);
    },
  ],
  [
    WINDOWS_FIREWALL_CHECK_ID,
    mergePackageRecordStates,
  ],
  [
    WINDOWS_CRATE_TESTS_CHECK_ID,
    mergePackageRecordStates,
  ],
  [
    RUST_TESTS_CHECK_ID,
    mergePackageRecordStates,
  ],
  [
    CONTAINER_TESTS_CHECK_ID,
    function mergeContainerTestRecordStates({ states, }: { readonly states: readonly string[]; },): string {
      return mergePackageRecordStates({
        states,
        isFolder: isContainerTaskAddress,
      },);
    },
  ],
  [
    FUZZ_CHECK_ID,
    function mergeFuzzTaskRecordStates({ states, }: { readonly states: readonly string[]; },): string {
      return mergePackageRecordStates({
        states,
        isFolder: isFuzzTaskAddress,
      },);
    },
  ],
  [
    GUARD_INSPECTIONS_CHECK_ID,
    function mergeGuardInspectionRecordStates({ states, }: { readonly states: readonly string[]; },): string {
      return mergePackageRecordStates({
        states,
        isFolder: isGuardInspectionCaseToken,
      },);
    },
  ],
],);

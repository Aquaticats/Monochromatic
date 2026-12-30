/**
 The files each daily-update group may change, and the mirror reference offset its commands carry.

 @module
 */

import {
  MILLISECONDS_PER_SECOND,
  type PathSelector,
} from './daily-update-plan-shapes.ts';

/**
 Milliseconds between the instant the offline proof evaluates time-dependent policy as of and the later instant its
 online writer evaluates it as of, which is the start of their step.

 pnpm's verification cache answers a run with a record checked at an instant no later than the reader's, and one later
 than the reader's does not answer for it (`past_check_time_is_not_later`,
 `pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/policy_snapshot.rs:140-171`, tag `v12.26.0`), so
 the writer runs first and carries the later instant: the verdict it records cannot answer for the proof that follows it.
 */
export const MIRROR_WRITE_REFERENCE_OFFSET_MS: number = MILLISECONDS_PER_SECOND;

/**
 The files of library checksums the Gradle builds verify their downloads against, one per build
 (`package/gradle/write-library-checksums`).
 */
export const GRADLE_CHECKSUM_FILES: PathSelector = {
  exact: [
    'package/linter/kotlin/gradle/verification-metadata.xml',
    'package/music-player/android-app/gradle/verification-metadata.xml',
  ],
  suffixes: [],
};

/**
 Repo-relative path of the Playwright image file both the toolchain group's bun pin and the dependency group's Playwright
 image pin write.
 */
export const PLAYWRIGHT_DOCKERFILE = 'playwright.Dockerfile';

/**
 The repository toolchain group's files: the lock, the plan it is resolved from, the Dylint library's toolchain file the
 generator writes from the lock's `rust` row, the Playwright image file the generator writes the lock's `bun` row into,
 and the pnpm Windows archive checksum file the generator writes from the lock's `pnpm` row and GitHub's asset digest.
 */
export const TOOLCHAIN_LOCK: PathSelector = {
  exact: [
    'chromapm.lock.json',
    'package/linter/monochromatic-lint-closure/rust-toolchain.toml',
    PLAYWRIGHT_DOCKERFILE,
    'package/mvm/cli/src/windows-pnpm-win32-x64.sha256.json',
  ],
  suffixes: [],
};

/**
 The file the pnpm catalog is declared in, which a hold writes a family's version into for one retry.
 */
export const WORKSPACE_FILE = 'pnpm-workspace.yaml';

/**
 The lock that records what each catalog entry resolved to, which is the version a hold puts a family back to.
 */
export const PNPM_LOCK_FILE = 'pnpm-lock.yaml';

/**
 The Pants sandbox dependency manifest built from the lock and the installed store entries.
 */
export const SANDBOX_DEPS_FILE = 'sandbox-deps.json';

/**
 The pnpm files the dependency group changes.
 */
export const PNPM_FILES: PathSelector = {
  exact: [
    PNPM_LOCK_FILE,
    WORKSPACE_FILE,
  ],
  suffixes: [],
};

/**
 The pnpm files and the Playwright image file the step that proves the lock also writes.
 */
export const PNPM_FILES_AND_PLAYWRIGHT_IMAGE: PathSelector = {
  exact: [
    ...PNPM_FILES.exact,
    PLAYWRIGHT_DOCKERFILE,
  ],
  suffixes: [],
};

/**
 The Cargo lock files at any depth.
 */
export const CARGO_LOCKS: PathSelector = {
  exact: ['Cargo.lock',],
  suffixes: ['/Cargo.lock',],
};

/**
 The Rust catalog, the manifests it renders into and the lock files.
 */
export const RUST_DEPENDENCY_FILES: PathSelector = {
  exact: [
    'rust-catalog.toml',
    'Cargo.lock',
    'Cargo.toml',
  ],
  suffixes: [
    '/Cargo.lock',
    '/Cargo.toml',
  ],
};

/**
 The file this machine's dependency holds are written down in, beside the update's other state.
 */
export { DEPENDENCY_HOLDS_FILE, } from './cache-folder-paths.ts';

/**
 Everything the dependency group may change.
 */
export const DEPENDENCY_FILES: PathSelector = {
  exact: [
    ...PNPM_FILES.exact,
    SANDBOX_DEPS_FILE,
    ...RUST_DEPENDENCY_FILES.exact,
    PLAYWRIGHT_DOCKERFILE,
  ],
  suffixes: RUST_DEPENDENCY_FILES.suffixes,
};

/**
 Files that no step of a group changes.
 */
export const NO_FILES: PathSelector = {
  exact: [],
  suffixes: [],
};

/**
 File name of the machine-global plan, beside the lock in the same scope folder (`scope.rs`, `global_scope`: both files
 are joined onto the profile's `monochromatic-dev/toolchain`).
 */
export const GLOBAL_PLAN_FILE_NAME = 'chromapm.plan.jsonc';

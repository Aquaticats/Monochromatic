/**
 The checks of `.github/workflows/push-checks.yml` that can run on a machine `mvm` rents for them, and what each of them
 does there (doc/decision/ci-provider.md).

 Imports nothing, because the step on the rented machine reads it with a Node that has no package installed yet.

 @module
 */

/**
 What a rented machine does for one check: the steps its job on GitHub has after the checkout.
 */
export type RentedCheck = {
  /**
   The programs that prepare the machine, in their order.
   */
  readonly preparation: readonly string[];
  /**
   The program that checks.
   */
  readonly check: string;
  /**
   The components of the Rust toolchain the check needs.
   */
  readonly components: string;
  /**
   The tools every crate of the check needs, beside those a preparing step names.
   */
  readonly tools: string;
  /**
   After how many minutes no further crate starts.
   */
  readonly startLimitMinutes: string;
  /**
   The variables of the command line the steps carry from the machine that rented it.
   */
  readonly environment?: readonly string[];
};

/**
 The name of a check that can be rented for, as the catalogue gives it.
 */
export type RentedCheckId = 'closure-rust' | 'ide-release-x64' | 'rust-lint' | 'rust-tests';

/**
 Each check by its name in the catalogue.
 */
export const RENTED_CHECKS: Readonly<Record<RentedCheckId, RentedCheck>> = {
  'closure-rust': {
    preparation: [
      'ci-push-checks-closure-libraries.ts',
      'ci-push-checks-system-libraries-install.ts',
      'rust-toolchain-setup.ts',
      'repo-tools-setup.ts',
      'ci-push-checks-closure-prepare.ts',
    ],
    check: 'ci-push-checks-closure-changed.ts',
    components: 'rustc-dev',
    tools: 'cargo-dylint dylint-link monochromatic-lint zig',
    startLimitMinutes: '65',
  },
  'ide-release-x64': {
    preparation: [],
    check: 'ide-release-x64-rented-leg.ts',
    components: '',
    tools: '',
    startLimitMinutes: '150',
    environment: [
      'GITHUB_JOB',
      'LEG',
      'VERSION',
    ],
  },
  'rust-lint': {
    preparation: [
      'ci-push-checks-rust-lint-job-libraries.ts',
      'ci-push-checks-system-libraries-install.ts',
      'rust-toolchain-setup.ts',
      'repo-tools-setup.ts',
      'ci-push-checks-rust-lint-job-toolchain.ts',
    ],
    check: 'ci-push-checks-rust-lint-job-changed.ts',
    components: 'clippy rustfmt rustc-dev llvm-tools',
    tools: 'zig dylint-link cargo-about',
    startLimitMinutes: '65',
  },
  'rust-tests': {
    preparation: [
      'ci-push-checks-rust-tests-prepare-runner.ts',
      'ci-push-checks-system-libraries-install.ts',
      'rust-toolchain-setup.ts',
      'repo-tools-setup.ts',
    ],
    check: 'ci-push-checks-rust-tests-changed.ts',
    components: 'rust-src clippy rustfmt rustc-dev llvm-tools',
    tools: '',
    startLimitMinutes: '50',
  },
};

/**
 Whether a check can go to a rented machine.

 @param id - a check's name in the catalogue

 @returns whether it has steps for one

 @example
 ```ts
 isRentedCheckId('rust-lint'); // true
 ```
 */
export function isRentedCheckId(id: string,): id is RentedCheckId {
  return Object.hasOwn(
    RENTED_CHECKS,
    id,
  );
}

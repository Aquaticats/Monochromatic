/**
 The tests leg of the x64 IDE release on a rented machine: the product's crates, the runner they need, then their Rust
 tests and speed tasks.

 Imports only `node:` and sibling files that need no installed package.

 @module
 */

import {
  afterStep,
  runStepProgram,
  stepPathOf,
} from './ide-release-x64-rented-steps.ts';
import {
  failWith,
} from './github-actions-step-support.ts';

/**
 The product's crates and the environment that carries them.

 @param environment - The variables the leg starts with, with the product named

 @returns The variables after the selection step, with the package list

 @example
 ```ts
 await environmentWithCrates(environment);
 ```
 */
async function environmentWithCrates(environment: Readonly<Record<string, string>>,): Promise<Record<string, string>> {
  /**
   What the selection step left.
   */
  const step = await runStepProgram({
    program: stepPathOf('product-release-tests-packages.ts',),
    cwd: process.cwd(),
    environment,
  },);
  /**
   The outputs the selection step wrote.
   */
  const { outputs, } = step;
  /**
   The crates the product is built from.
   */
  const packages = outputs.packages
    ?? failWith({
      message: "::error::product-release-tests-packages.ts wrote no packages output, so the IDE's crates cannot be tested.",
      status: 1,
    },);
  return {
    ...afterStep({
      environment,
      result: step,
    },),
    PACKAGES: packages,
  };
}

/**
 The environment after the step that says what the crates need of the runner.

 @param environment - The variables the leg has so far

 @returns The variables after the step, with the libraries and tools it named

 @example
 ```ts
 await environmentWithRunnerNeeds(environment);
 ```
 */
async function environmentWithRunnerNeeds(environment: Readonly<Record<string, string>>,): Promise<Record<string, string>> {
  /**
   What the preparation step left.
   */
  const step = await runStepProgram({
    program: stepPathOf('ci-push-checks-rust-tests-prepare-runner.ts',),
    cwd: process.cwd(),
    environment,
  },);
  /**
   The outputs the preparation step wrote.
   */
  const { outputs, } = step;
  return {
    ...afterStep({
      environment,
      result: step,
    },),
    LIBRARIES: outputs.libraries ?? '',
    TOOLS: outputs.tools ?? '',
  };
}

/**
 Installs the system libraries the crates need.

 @param environment - The variables the leg has so far

 @returns The variables after the install step

 @example
 ```ts
 await environmentWithLibraries(environment);
 ```
 */
async function environmentWithLibraries(environment: Readonly<Record<string, string>>,): Promise<Record<string, string>> {
  /**
   What the install step left.
   */
  const step = await runStepProgram({
    program: stepPathOf('ci-push-checks-system-libraries-install.ts',),
    cwd: process.cwd(),
    environment,
  },);
  return afterStep({
    environment,
    result: step,
  },);
}

/**
 Installs the pinned Rust toolchain with the components the crate tests read.

 @param environment - The variables the leg has so far

 @returns The variables after the toolchain step

 @example
 ```ts
 await environmentWithRustToolchain(environment);
 ```
 */
async function environmentWithRustToolchain(environment: Readonly<Record<string, string>>,): Promise<Record<string, string>> {
  /**
   What the toolchain step left.
   */
  const step = await runStepProgram({
    program: stepPathOf('rust-toolchain-setup.ts',),
    cwd: process.cwd(),
    environment: {
      ...environment,
      RUST_COMPONENTS: 'rust-src clippy rustfmt rustc-dev llvm-tools',
    },
  },);
  return afterStep({
    environment,
    result: step,
  },);
}

/**
 Installs the repository tools the crate tests run.

 @param environment - The variables the leg has so far

 @returns The variables after the tools step

 @example
 ```ts
 await environmentWithTools(environment);
 ```
 */
async function environmentWithTools(environment: Readonly<Record<string, string>>,): Promise<Record<string, string>> {
  /**
   What the tools step left.
   */
  const step = await runStepProgram({
    program: stepPathOf('repo-tools-setup.ts',),
    cwd: process.cwd(),
    environment,
  },);
  return afterStep({
    environment,
    result: step,
  },);
}

/**
 Tests the crates this release ships.

 @param environment - The variables the leg has so far

 @returns The variables after the test step

 @example
 ```ts
 await environmentWithTests(environment);
 ```
 */
async function environmentWithTests(environment: Readonly<Record<string, string>>,): Promise<Record<string, string>> {
  /**
   What the test step left.
   */
  const step = await runStepProgram({
    program: stepPathOf('ci-push-checks-rust-tests-changed.ts',),
    cwd: process.cwd(),
    environment: {
      ...environment,
      START_LIMIT_MINUTES: '50',
    },
  },);
  return afterStep({
    environment,
    result: step,
  },);
}

/**
 Runs the tests leg: the product's crates, the runner they need, then their Rust tests and speed tasks.

 @param start - The variables the leg starts with

 @example
 ```ts
 await runTestsLeg(initialEnvironment());
 ```
 */
export async function runTestsLeg(start: Readonly<Record<string, string>>,): Promise<void> {
  /**
   The crates the product is built from.
   */
  const withCrates = await environmentWithCrates({
    ...start,
    RELEASED_PRODUCT: 'ide',
  },);
  /**
   The environment after the runner needs are read.
   */
  const withRunnerNeeds = await environmentWithRunnerNeeds(withCrates,);
  /**
   The environment after the system libraries are installed.
   */
  const withLibraries = await environmentWithLibraries(withRunnerNeeds,);
  /**
   The environment after the Rust toolchain is installed.
   */
  const withRustToolchain = await environmentWithRustToolchain(withLibraries,);
  /**
   The environment after the repository tools are installed.
   */
  const withTools = await environmentWithTools(withRustToolchain,);
  /**
   The environment after the crate tests passed.
   */
  const tested = await environmentWithTests(withTools,);
  await runStepProgram({
    program: stepPathOf('product-release-speed-tasks.ts',),
    cwd: process.cwd(),
    environment: tested,
  },);
}

/**
 How many crates of the Rust lint job run at once on this machine, and how many Cargo build jobs each gets.

 The share comes from the machine's processors and memory, read at run time, never from a typed number for one kind of
 runner. One crate reserves two processors and 4 GiB: Pants starts a few processes of its own per target, and Cargo
 starts up to as many compilers as the machine has processors unless its own configuration caps them, so a crate can
 hold several gigabytes while several cold crates compile together. Two processors per crate keep the Cargo fan-out
 from being multiplied by more crates than the machine can feed, and 4 GiB per crate plus 2 GiB for the runner, Node
 and Pants keep several crates from swapping the machine's memory. A hosted GitHub machine of 4 processors and 16 GiB
 therefore runs two crates at once, a Namespace machine of 16 processors and 32 GiB seven.

 Cargo's build jobs per crate are the machine's processors divided by the crates running at once, so the crates of a
 leg together use about the machine's processors rather than their product. `CARGO_BUILD_JOBS` does not pass through
 Pants, so the job's toolchain step writes that number into Cargo's own configuration.

 @module
 */

import {
  availableParallelism,
  totalmem,
} from 'node:os';

//region The machine's share

/**
 Bytes in one GiB, as the machine's memory is accounted here.
 */
const BYTES_PER_GIBIBYTE = 1024 ** 3;

/**
 Processors one crate reserves for its Pants starts and Cargo jobs.
 */
export const RUST_LINT_PROCESSORS_PER_CRATE: number = 2;

/**
 Memory one crate reserves for Pants, Cargo and its compiler processes.
 */
export const RUST_LINT_MEMORY_PER_CRATE_BYTES: number = 4 * BYTES_PER_GIBIBYTE;

/**
 Memory kept for the runner, Node, Pants and the step itself beside the crates.
 */
export const RUST_LINT_RUNNER_MEMORY_BYTES: number = 2 * BYTES_PER_GIBIBYTE;

/**
 How many crates may run at once on a machine with the given processors and memory.

 @param processors - whole processors the machine has

 @param totalMemoryBytes - the machine's memory in bytes

 @returns at least one crate, and no more than the processors and memory shares allow

 @example
 ```ts
 cratesAtOnceOf({ processors: 4, totalMemoryBytes: 16 * 1024 ** 3 }); // 2
 ```
 */
export function cratesAtOnceOf({
  processors,
  totalMemoryBytes,
}: {
  readonly processors: number;
  readonly totalMemoryBytes: number;
},): number {
  /**
   Crates the processors can feed, one per two processors.
   */
  const byProcessors = Math.floor(
    processors / RUST_LINT_PROCESSORS_PER_CRATE,
  );
  /**
   Memory left for crates after the runner's own share.
   */
  const memoryForCrates = Math.max(
    0,
    totalMemoryBytes - RUST_LINT_RUNNER_MEMORY_BYTES,
  );
  /**
   Crates the memory can hold, one per 4 GiB.
   */
  const byMemory = Math.floor(
    memoryForCrates / RUST_LINT_MEMORY_PER_CRATE_BYTES,
  );
  return Math.max(
    1,
    Math.min(
      byProcessors,
      byMemory,
    ),
  );
}

/**
 How many crates may run at once on the machine running this program.

 @returns at least one crate

 @example
 ```ts
 cratesAtOnceOnThisMachine();
 ```
 */
export function cratesAtOnceOnThisMachine(): number {
  return cratesAtOnceOf({
    processors: availableParallelism(),
    totalMemoryBytes: totalmem(),
  },);
}

/**
 Cargo's build jobs for one crate when a leg runs the given number of crates at once.

 @param processors - whole processors the machine has

 @param cratesAtOnce - how many crates run at once on that machine

 @returns at least one Cargo build job

 @example
 ```ts
 cargoJobsPerCrateOf({ processors: 4, cratesAtOnce: 2 }); // 2
 ```
 */
export function cargoJobsPerCrateOf({
  processors,
  cratesAtOnce,
}: {
  readonly processors: number;
  readonly cratesAtOnce: number;
},): number {
  return Math.max(
    1,
    Math.floor(
      processors / Math.max(
        1,
        cratesAtOnce,
      ),
    ),
  );
}

/**
 Cargo's build jobs for one crate on the machine running this program.

 @returns at least one Cargo build job

 @example
 ```ts
 cargoJobsPerCrateOnThisMachine();
 ```
 */
export function cargoJobsPerCrateOnThisMachine(): number {
  /**
   Whole processors the machine has.
   */
  const processors = availableParallelism();
  return cargoJobsPerCrateOf({
    processors,
    cratesAtOnce: cratesAtOnceOf({
      processors,
      totalMemoryBytes: totalmem(),
    },),
  },);
}

//endregion The machine's share

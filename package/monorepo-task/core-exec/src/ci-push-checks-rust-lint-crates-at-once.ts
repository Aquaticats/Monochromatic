/**
 How many crates of the Rust lint job run at once on this machine.

 The share comes from the machine's processors and memory, read at run time, never from a typed number for one kind of
 runner. Measured on 2026-12-26 over all 91 crates: six at once on a Namespace machine of 16 processors and 32 GB took 623
 seconds with nothing built before and 264 with everything built, and memory held although Cargo starts a compiler for
 each processor in every crate (runs 51946926452 and 51948528397). Two at once on a GitHub machine of 4 processors and
 16 GB saved nothing, 115 machine-minutes against 117 for one after another (run 51952473669), because one crate's
 compilers keep all four busy. So a crate reserves two and a half processors and 4 GiB.

 @module
 */

import {
  availableParallelism,
  totalmem,
} from 'node:os';

//region The machine's share

/**
 Processors one crate reserves.
 */
export const RUST_LINT_PROCESSORS_PER_CRATE: number = 2.5;

/**
 Memory one crate reserves for Pants, Cargo and its compiler processes.
 */
export const RUST_LINT_MEMORY_PER_CRATE_BYTES: number = 4_294_967_296;

/**
 Memory kept for the runner, Node, Pants and the step itself beside the crates.
 */
export const RUST_LINT_RUNNER_MEMORY_BYTES: number = 2_147_483_648;

/**
 How many crates may run at once on a machine with the given processors and memory.

 @param processors - whole processors the machine has

 @param totalMemoryBytes - the machine's memory in bytes

 @returns at least one crate, and no more than the processors and memory shares allow

 @example
 ```ts
 cratesAtOnceOf({ processors: 16, totalMemoryBytes: 32 * 1024 ** 3 }); // 6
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
   Crates the processors can feed.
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

//endregion The machine's share

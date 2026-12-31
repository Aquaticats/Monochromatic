/**
 How many packages of the package tests check run at once on this machine.

 The share comes from the machine's processors and memory, read at run time, never from a typed number for one kind of
 runner. A package reserves two processors for its Pants run, its compiler and its unit test workers, and 2 GiB, beside
 2 GiB for the runner, Node and Pants. A hosted GitHub machine of 4 processors and 16 GiB therefore runs two packages at
 once, and a Namespace machine of 16 processors and 32 GiB runs eight.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

//region Constants

/**
 Processors one package reserves.
 */
export const PACKAGE_TESTS_PROCESSORS_PER_PACKAGE: number = 2;

/**
 Memory one package reserves for Pants, its build and its tests.
 */
export const PACKAGE_TESTS_MEMORY_PER_PACKAGE_BYTES: number = 2_147_483_648;

/**
 Memory kept for the runner, Node, Pants and the step itself beside the packages.
 */
export const PACKAGE_TESTS_RUNNER_MEMORY_BYTES: number = 2_147_483_648;

//endregion Constants

//region The machine's share

/**
 How many packages may run at once on a machine with the given processors and memory.

 @param processors - whole processors the machine has

 @param totalMemoryBytes - the machine's memory in bytes

 @returns at least one package, and no more than the processors and memory shares allow

 @example
 ```ts
 packagesAtOnceOf({ processors: 4, totalMemoryBytes: 16 * 1024 ** 3 }); // 2
 ```
 */
export function packagesAtOnceOf({
  processors,
  totalMemoryBytes,
}: {
  readonly processors: number;
  readonly totalMemoryBytes: number;
},): number {
  /**
   Packages the processors can feed.
   */
  const byProcessors = Math.floor(
    processors / PACKAGE_TESTS_PROCESSORS_PER_PACKAGE,
  );
  /**
   Memory left for packages after the runner's own share.
   */
  const memoryForPackages = Math.max(
    0,
    totalMemoryBytes - PACKAGE_TESTS_RUNNER_MEMORY_BYTES,
  );
  /**
   Packages the memory can hold, one per 2 GiB.
   */
  const byMemory = Math.floor(
    memoryForPackages / PACKAGE_TESTS_MEMORY_PER_PACKAGE_BYTES,
  );
  return Math.max(
    1,
    Math.min(
      byProcessors,
      byMemory,
    ),
  );
}

//endregion The machine's share

/**
 The memory a rented machine is asked for when the caller names processors and
 no memory: one number per processor, written once for every place that rents.

 A caller's own `--memory` always wins. A request that names neither number keeps
 the default floors, 4 vCPUs and 8 GiB, which this ratio gives as 4 times 2.

 @module
 */

//region The ratio

/**
 Memory each requested processor asks for, in gibibytes.

 Measured by the session that wrote this rule: the whole suite of the Git
 wrapper (`package/git-policy/cli`) ran well with 16 GiB at 8 processors and
 32 GiB at 16, while small jobs of mvm's own tests peaked at 1.6 GiB on 4
 processors. More records of real runs, one for each job, are kept by mvm's
 run record store.

 @example
 ```ts
 MEMORY_GIB_PER_VCPU; // 2
 ```
 */
const MEMORY_GIB_PER_VCPU: number = 2;

//endregion The ratio

//region The answer

/**
 Answers the memory a request asks for, in gibibytes, from the processors it
 asks for and the memory it named.

 @param memoryGiB - memory the caller named, which always wins

 @param vcpus - processors the request asks for, already filled with the backend's default

 @returns memory in gibibytes

 @example
 ```ts
 memoryGiBForProcessors({ vcpus: 8 }); // 16
 memoryGiBForProcessors({ memoryGiB: 4, vcpus: 8 }); // 4
 ```
 */
export function memoryGiBForProcessors({
  memoryGiB,
  vcpus,
}: {
  readonly memoryGiB?: number;
  readonly vcpus: number;
},): number {
  return memoryGiB ?? (vcpus * MEMORY_GIB_PER_VCPU);
}

//endregion The answer

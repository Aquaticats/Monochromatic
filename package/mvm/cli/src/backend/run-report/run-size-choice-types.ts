/**
 Shapes shared by the record-based size choice and the code that reads run
 records for it.

 @module
 */

//region Shapes

/**
 One size a rented provider offers, as far as the size choice needs it.

 @example
 ```ts
 const size: ProviderSize = { vcpus: 4, memoryGiB: 8 };
 ```
 */
export type ProviderSize = {
  /**
   Virtual CPUs the size has.
   */
  readonly vcpus: number;
  /**
   Memory the size has, in gibibytes, when the provider states it.
   */
  readonly memoryGiB?: number;
};

/**
 Why a size was chosen, in a word a log or report can carry.
 */
export type SizeChoiceReason =
  | 'no-history'
    | 'cheapest-record'
    | 'smaller-neighbour'
    | 'larger-neighbour';

/**
 The size chosen from a job's run records, why, and the plain line a caller
 prints on standard error.

 @example
 ```ts
 const choice: RunSizeChoice = { vcpus: 4, memoryGiB: 8, reason: 'no-history', line: '…' };
 ```
 */
export type RunSizeChoice = {
  /**
   Virtual CPUs to ask the provider for.
   */
  readonly vcpus: number;
  /**
   Memory to ask the provider for, in whole gibibytes.
   */
  readonly memoryGiB: number;
  /**
   Rule that chose the size.
   */
  readonly reason: SizeChoiceReason;
  /**
   One plain line naming the size, its numbers and how to name another.
   */
  readonly line: string;
};

//endregion Shapes

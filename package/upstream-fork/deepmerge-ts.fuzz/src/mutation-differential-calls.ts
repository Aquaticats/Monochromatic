/**
 Types and entry-point calls of the differential check.
 
 @module
 */

import { MutationStepError, } from './mutation-container.ts';


/**
 A loaded deepmerge-ts bundle's module namespace.
 */
export type Library = object;

/**
 One call: its inputs (labelled before it runs) and the call itself.
 */
export type Call = {
  readonly inputs: readonly unknown[];
  readonly run: () => readonly unknown[];
};

/**
 One category: draws fresh cases for a library.
 */
export type DifferentialCase = {
  readonly name: string;
  readonly calls: (options: {
    readonly library: Library;
    readonly runs: number;
  },) => Promise<readonly Call[]>;
};

/**
 Call a default entry point of a bundle.

 @param library - Bundle exports.

 @param name - Export name, such as `deepmerge`.

 @param args - Arguments.

 @returns Its return value.

 @throws {@link MutationStepError} When the export is not a function.

 @example
 ```ts
 callEntry({ args: [{}, {},], library, name: 'deepmerge', });
 ```
 */
export function callEntry(
  {
    library,
    name,
    args,
  }: {
    readonly library: Library;
    readonly name: string;
    readonly args: readonly unknown[];
  },
): unknown {
  /**
   Export under test.
   */
  const entry: unknown = Reflect.get(
    library,
    name,
  );
  if ((typeof entry) !== 'function')
    throw new MutationStepError(`bundle has no function export ${name}`,);
  /**
   Return value of the call.
   */
  const returned: unknown = Reflect.apply(
    entry,
    undefined,
    args,
  );
  return returned;
}

/**
 Call a custom entry point's merge function.

 @param library - Bundle exports.

 @param name - Custom export name, such as `deepmergeCustom`.

 @param options - Built options.

 @param args - Merge arguments.

 @returns The merge function's return value.

 @example
 ```ts
 callCustom({ args, library, name: 'deepmergeCustom', options, });
 ```
 */
export function callCustom(
  {
    library,
    name,
    options,
    args,
  }: {
    readonly library: Library;
    readonly name: string;
    readonly options: Readonly<Record<string, unknown>>;
    readonly args: readonly unknown[];
  },
): unknown {
  return callEntry({
    args,
    library: { merge: callEntry({
      args: [options,],
      library,
      name,
    },), },
    name: 'merge',
  },);
}

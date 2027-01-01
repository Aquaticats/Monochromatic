/**
 Argument construction helpers for the tsrs wrapper (`src/tsrs-filter.ts`).
 
 Keeps TypeScript 7 parallelism controls isolated from diagnostic filtering so
 the CLI wrapper stays under the repo's per-file line budget.
 
 @example
 ```ts
 buildTsrsArgs({
   cliArgs: ['--build'],
   singleThreadedEnv: '1',
 });
 // ['--build', '--singleThreaded']
 ```
 */

//region Constants

/**
 Environment variable that asks the tsrs wrapper to pass TypeScript's `--singleThreaded` flag.
 
 The root Pants target sets this so concurrently running `lint.types` targets
 do not each start a full TypeScript worker pool. Direct package-local invocations leave it unset.
 
 @example
 ```python
 extra_env_vars=["TSRS_SINGLE_THREADED=1"]
 ```
 */
export const SINGLE_THREADED_ENV = 'TSRS_SINGLE_THREADED';

/**
 TypeScript 7 flag that disables compiler-internal parallelism.
 
 @example
 ```bash
 tsrs --singleThreaded --build
 ```
 */
const SINGLE_THREADED_FLAG = '--singleThreaded';

/**
 TypeScript build-mode flags that must remain first in the forwarded argv.
 
 @example
 ```bash
 tsrs --build --singleThreaded
 ```
 */
const BUILD_MODE_FLAGS = new Set([
  '--build',
  '-b',
],);

/**
 Environment values that intentionally opt out of single-threaded injection.
 
 @example
 ```bash
 TSRS_SINGLE_THREADED=false node package/monorepo-task/core-exec/src/tsrs-filter.ts --build
 ```
 */
const DISABLED_SINGLE_THREADED_VALUES = new Set([
  '0',
  'false',
  'no',
  'off',
],);

/**
 Default TypeScript arguments used when the tsrs wrapper receives no CLI arguments.
 
 @example
 ```bash
 node package/monorepo-task/core-exec/src/tsrs-filter.ts
 # forwards: tsrs --build
 ```
 */
const DEFAULT_TSRS_ARGS = ['--build',] as const;

//endregion Constants

//region Helpers

/**
 Tests whether caller arguments already decide TypeScript's single-threaded mode.
 
 @param args - arguments that will be forwarded to `tsrs`
 
 @returns whether `--singleThreaded` already appears in flag or assignment form
 
 @example
 ```ts
 hasExplicitSingleThreadedFlag(['--singleThreaded', '--build']);
 // true
 ```
 */
function hasExplicitSingleThreadedFlag(args: readonly string[],): boolean {
  return args.some(function isSingleThreadedFlag(arg,): boolean {
    return (arg === SINGLE_THREADED_FLAG)
      || arg.startsWith(`${SINGLE_THREADED_FLAG}=`,);
  },);
}

/**
 Tests whether the environment requests TypeScript single-threaded mode.
 
 @param envValue - raw `TSRS_SINGLE_THREADED` value
 
 @returns whether the value should cause flag injection
 
 @example
 ```ts
 isSingleThreadedEnvEnabled('1');
 // true
 isSingleThreadedEnvEnabled('false');
 // false
 ```
 */
function isSingleThreadedEnvEnabled(envValue: string,): boolean {
  /**
   Trimmed, case-normalized environment value used for boolean-like opt-out checks.
   */
  const normalizedValue = envValue.trim()
    .toLowerCase();

  if (normalizedValue.length
    === 0)
    return false;

  return !DISABLED_SINGLE_THREADED_VALUES.has(normalizedValue,);
}

/**
 Injects TypeScript's single-threaded flag while preserving build-mode argv rules.
 
 TypeScript requires `--build` to be the first command-line argument, so build-mode
 runs receive `--singleThreaded` immediately after the build flag.
 
 @param args - arguments that will be forwarded to `tsrs`
 
 @returns arguments with `--singleThreaded` inserted at a tsrs-valid position
 
 @example
 ```ts
 injectSingleThreadedFlag(['--build', '--noEmit']);
 // ['--build', '--singleThreaded', '--noEmit']
 ```
 */
function injectSingleThreadedFlag(args: readonly string[],): readonly string[] {
  /**
   First forwarded argument, or an empty sentinel when no argument exists.
   */
  const firstArg = args[0]
    ?? '';

  if (BUILD_MODE_FLAGS.has(firstArg,)) {
    return [
      firstArg,
      SINGLE_THREADED_FLAG,
      ...args.slice(1,),
    ];
  }

  return [
    SINGLE_THREADED_FLAG,
    ...args,
  ];
}

//endregion Helpers

//region Public API

/**
 Builds arguments forwarded to TypeScript.
 
 Defaults to `--build` when no CLI arguments are present, and injects
 `--singleThreaded` when `TSRS_SINGLE_THREADED` is enabled unless the caller
 already supplied the flag explicitly.
 
 @param cliArgs - wrapper CLI arguments after the executable path
 
 @param singleThreadedEnv - raw `TSRS_SINGLE_THREADED` value, omitted when unset
 
 @returns final arguments to pass to `tsrs`
 
 @example
 ```ts
 buildTsrsArgs({
   cliArgs: ['--build'],
   singleThreadedEnv: '1',
 });
 // ['--build', '--singleThreaded']
 ```
 
 @internal
 */
export function buildTsrsArgs({
  cliArgs,
  singleThreadedEnv,
}: {
  readonly cliArgs: readonly string[];
  readonly singleThreadedEnv?: string;
},): readonly string[] {
  /**
   Caller arguments or the wrapper default, copied so returned arrays are independent.
   */
  const baseArgs = cliArgs.length
    > 0
    ? [...cliArgs,]
    : [...DEFAULT_TSRS_ARGS,];

  if ((singleThreadedEnv === undefined)
    || (!isSingleThreadedEnvEnabled(singleThreadedEnv,))
    || hasExplicitSingleThreadedFlag(baseArgs,))
    return baseArgs;

  return injectSingleThreadedFlag(baseArgs,);
}

//endregion Public API

/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
// options for stress-native.
/**
 The VALUE_20 value used by this script.
 */
const VALUE_20 = 20;
/**
 The VALUE_4 value used by this script.
 */
const VALUE_4 = 4;
/**
 The VALUE_60 value used by this script.
 */
export const VALUE_60 = 60;
/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
export const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_64 value used by this script.
 */
export const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
export const BYTES_PER_KIBIBYTE = 1_024;
/**
 The VALUE_5_000 value used by this script.
 */
export const VALUE_5_000 = 5_000;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
export const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_30 value used by this script.
 */
export const VALUE_30 = 30;

/**
 The options of one stress run, from the command line.
 */
type Options = {
  readonly filter: string;
  /**
   Iterations each copy runs one after the other (`--stress-count`).
   */
  readonly count: number;
  /**
   Nextest invocations that run at the same time in the container.
   */
  readonly copies: number;
  /**
   Retries per test (`--retries`); the run proves the harness shows a pass after retry as FLAKY.
   */
  readonly retries: number;
  /**
   Test processes each copy runs at once (`--test-threads`).
   */
  readonly threads: number;
  /**
   Longest wall time of the whole run, after which the container is removed.
   */
  readonly deadlineMinutes: number;
};

/**
 The usage value.
 */
const usage = `Usage: node bin/stress-native.ts --filter <nextest filter expression> [--count 20] [--copies 4] [--retries 0] [--threads 2] [--deadline-minutes 60]
  --filter    nextest filter expression, for example 'test(rows_arriving_in_view)'; every selected test runs in each copy
  --count     iterations per copy, run one after the other
  --copies    concurrent nextest invocations in the 2-CPU container (each runs its tests in separate processes)
  --retries   nextest retries per test, 0 by default
  --threads   test processes each copy runs at once, 2 by default; copies times threads processes share 2 CPUs
  --deadline-minutes  the container is removed after this long, whatever has finished
The run never uses more than 2 CPUs and 2 GiB of memory, apart from the one build.`;

/**
 Read the command line.
 
 
 @returns The options with their defaults.
 
 @throws When an option is unknown, repeated without a value, or not a whole number where one is required.
 
 @param argv - arguments after the script name.
 */
function parse(argv: readonly string[]): Options {
  /**
   The values value.
   */
  const values = new Map<string, string>();
  for (let index = 0; index < argv.length; index += 2) {
    /**
     The name value.
     */
    const name = argv[index];
    /**
     The value value.
     */
    const value = argv[index + 1];
    if (((name === undefined) || (!name.startsWith('--'))) || (value === undefined)) {
      throw new Error(`Unreadable argument ${name ?? ''}.\n${usage}`);
    }
    values.set(
      name.slice(2),
      value
    );
  }
  /**
   The known value.
   */
  const known = new Set([
    'filter',
    'count',
    'copies',
    'retries',
    'threads',
    'deadline-minutes'
  ]);
  for (const name of values.keys()) {
    if (!known.has(name)) {
      throw new Error(`Unknown option --${name}.\n${usage}`);
    }
  }
  /**
   The whole function.
  
   @param name - The name argument.
  
   @param fallback - The fallback argument.
  
   @returns The whole result.
   */
  function whole({
    name,
    fallback
  }: {
    readonly name: string;
    readonly fallback: number
  }): number {
    /**
     The text value.
     */
    const text = values.get(name);
    if (text === undefined) {
      return fallback;
    }
    if (!/^[0-9]{1,6}$/u.test(text)) {
      throw new Error(`--${name} is "${text}", which is not a whole number.\n${usage}`);
    }
    return Number(text);
  }
  /**
   The filter value.
   */
  const filter = values.get('filter');
  if ((filter === undefined) || (filter === '')) {
    throw new Error(`--filter is required.\n${usage}`);
  }
  return {
    filter,
    count: Math.max(
      1,
      whole({
        name: 'count',
        fallback: VALUE_20
      })
    ),
    copies: Math.max(
      1,
      whole({
        name: 'copies',
        fallback: VALUE_4
      })
    ),
    retries: whole({
      name: 'retries',
      fallback: 0
    }),
    threads: Math.max(
      1,
      whole({
        name: 'threads',
        fallback: 2
      })
    ),
    deadlineMinutes: Math.max(
      1,
      whole({
        name: 'deadline-minutes',
        fallback: VALUE_60
      })
    ),
  };
}

/**
 The options value.
 */
export const options: Options = parse(process.argv
  .slice(2));

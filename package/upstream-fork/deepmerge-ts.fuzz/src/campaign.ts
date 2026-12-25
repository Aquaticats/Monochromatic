/**
 Fuzz campaign driver, run by the `fuzz` and `smoke` tasks inside a capped
 podman container.

 Each round draws one fresh seed and runs every `*.property.unit.test.ts`
 file as its own node process with that seed and the configured run count
 (see `./fuzz-budget.ts`). Without `DEEPMERGE_FUZZ_ROUNDS` the campaign runs
 until someone stops it; with it the campaign stops after that many rounds
 and exits 0. The first failing file stops the campaign at once, logs the
 file, seed and output, and writes a replay record (file, seed, run count,
 round, and the process output, which includes fast-check's shrunk
 counterexample and path) as JSON into the failure directory.

 Replay a record on the host with
 `DEEPMERGE_FUZZ_SEED=<seed> DEEPMERGE_FUZZ_NUM_RUNS=<runs> node <file>`.

 @module
 */

import { spawn, } from 'node:child_process';
import { randomInt, } from 'node:crypto';
import { once, } from 'node:events';
import {
  glob,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 Default runs per property per round when the task passes none.
 */
const DEFAULT_ROUND_RUNS = 10_000;

/**
 Environment variable giving the number of rounds before the campaign exits.
 Unset or empty runs until someone stops it.
 */
const ROUNDS_ENV_NAME = 'DEEPMERGE_FUZZ_ROUNDS';

/**
 Sentinel for an endless campaign, when no round limit is set.
 */
const NO_ROUND_LIMIT: unique symbol = Symbol('no-round-limit',);

/**
 Exclusive upper bound of drawn seeds (2^31), the positive 32-bit range
 fast-check accepts.
 */
const SEED_BOUND = 2_147_483_648;

/**
 Error ending the campaign at its first counterexample.
 */
export class CampaignFailureError extends Error {
  /**
   @param recordPath - Replay record written for the failure.
   */
  constructor(recordPath: string,) {
    super(`Counterexample found; replay record written to ${recordPath}`,);
    this.name = 'CampaignFailureError';
  }
}

/**
 Read a required environment variable.

 @param name - Variable the `fuzz` task sets.

 @returns Its non-empty value.

 @throws When the variable is missing, meaning the driver ran outside
   the task.

 @example
 ```ts
 const dir = requiredEnv('DEEPMERGE_FUZZ_FAILURE_DIR');
 ```
 */
function requiredEnv(name: string,): string {
  /**
   Raw value from the environment.
   */
  const value = process.env[name];
  if ((value === undefined) || (value === ''))
    throw new Error(`${name} is unset; run the campaign through \`pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:fuzz\``,);
  return value;
}

/**
 Run one property file for one round.

 @param file - Property file path relative to the package root.
 
 @param seed - Round seed.
 
 @param numRuns - Runs per property.

 @returns Whether the file passed, how it exited, and its combined output.

 @example
 ```ts
 const outcome = runFile({ file: 'src/x.property.unit.test.ts', seed: 1, numRuns: 10, });
 ```
 */
async function runFile(
  {
    file,
    seed,
    numRuns,
  }: {
    readonly file: string;
    readonly seed: number;
    readonly numRuns: number;
  },
): Promise<{
  readonly passed: boolean;
  readonly exit: string;
  readonly output: string;
}> {
  /**
   Running child process.
   */
  const child = spawn(
    'node',
    [
      // A property file that runs no property would otherwise read as a round that passed.
      '--import=@monochromatic-dev/test-harness-core/ts/refuse-a-test-file-that-ran-no-test.ts',
      file,
    ],
    {
      env: {
        ...process.env,
        DEEPMERGE_FUZZ_NUM_RUNS: String(numRuns,),
        DEEPMERGE_FUZZ_SEED: String(seed,),
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Output chunks in arrival order, stdout and stderr interleaved.
   */
  const chunks: Buffer[] = [];
  child.stdout
    .on(
    'data',
    function collectStdout(chunk: Buffer,) {
      chunks.push(chunk,);
    },
    );
  child.stderr
    .on(
    'data',
    function collectStderr(chunk: Buffer,) {
      chunks.push(chunk,);
    },
    );
  /**
   Exit code and signal once both streams closed.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  /**
   Exit code (`null` when a signal ended the child) and ending signal name.
   */
  const [
    code,
    signal,
  ] = closed;
  return {
    exit: ((typeof code) === 'number') ? `code ${String(code,)}` : `signal ${(typeof signal) === 'string' ? signal : 'unknown'}`,
    output: Buffer.concat(chunks,)
      .toString('utf8',),
    passed: code === 0,
  };
}

/**
 Read the campaign's round limit from its environment.

 @param raw - `DEEPMERGE_FUZZ_ROUNDS` value, absent when unset.

 @returns Positive whole number of rounds, or {@link NO_ROUND_LIMIT} for an
   endless campaign.

 @throws Error When a value is set but is not a positive whole number.

 @example
 ```ts
 const rounds = roundLimitOf(process.env.DEEPMERGE_FUZZ_ROUNDS);
 ```
 */
function roundLimitOf(raw?: string,): number | typeof NO_ROUND_LIMIT {
  if ((raw === undefined) || (raw === ''))
    return NO_ROUND_LIMIT;
  /**
   Numeric reading of the raw value.
   */
  const rounds = Number(raw,);
  if ((!Number.isInteger(rounds,)) || (rounds <= 0))
    throw new Error(`${ROUNDS_ENV_NAME} must be a positive whole number, got ${JSON.stringify(raw,)}`,);
  return rounds;
}

/**
 Run rounds until a property file fails, or for a configured number of rounds.

 @returns Nothing after the last requested round passed.

 @throws {@link CampaignFailureError} At the first counterexample, after writing its
   replay record.

 @example
 ```ts
 await runCampaign();
 ```
 */
export async function runCampaign(): Promise<void> {
  /**
   Directory receiving replay records; the only writable mount.
   */
  const failureDir = requiredEnv('DEEPMERGE_FUZZ_FAILURE_DIR',);
  /**
   Round count that ends the campaign, or {@link NO_ROUND_LIMIT} to run until stopped.
   */
  const roundLimit = roundLimitOf(process.env[ROUNDS_ENV_NAME],);
  /**
   Runs per property per round.
   */
  const numRuns = Number(process.env
    .DEEPMERGE_FUZZ_ROUND_RUNS
    ?? DEFAULT_ROUND_RUNS,);
  if ((!Number.isInteger(numRuns,)) || (numRuns <= 0))
    throw new Error(`DEEPMERGE_FUZZ_ROUND_RUNS must be a positive integer, got ${String(numRuns,)}`,);
  /**
   Property files, sorted so rounds are comparable.
   */
  const files = (await Array.fromAsync(glob('src/**/*.property.unit.test.ts',),)).toSorted();
  /**
   What ends the campaign after the banner's round count.
   */
  const ending = (roundLimit === NO_ROUND_LIMIT)
    ? 'Ctrl-C to stop'
    : `${String(roundLimit,)} round${roundLimit === 1 ? '' : 's'} then exit`;
  console.log(`Campaign over ${String(files.length,)} property files, ${String(numRuns,)} runs each per round; ${ending}`,);
  await mkdir(
    failureDir,
    { recursive: true, },
  );
  // The round number is the loop's own subject: it names the failure record and
  // the log line, and no collection holds the rounds, so a `for...of` would have
  // to build the collection the counter is producing.
  for (let round = 1; round <= Number.MAX_SAFE_INTEGER; round += 1) {
    /**
     Seed shared by every file this round.
     */
    const seed = randomInt(SEED_BOUND,);
    for (const file of files) {
      /**
       Outcome of this file's round.
       */
      // Files run one at a time on purpose: the container has two CPUs, and a
      // counterexample must stop the campaign before later files run.
      // oxlint-disable-next-line eslint/no-await-in-loop -- sequential by design, see the comment above.
      const outcome = await runFile({
        file,
        numRuns,
        seed,
      },);
      if (!outcome.passed) {
        /**
         Replay record location, unique per failure.
         */
        const recordPath = join(
          failureDir,
          `${new Date().toISOString()
            .replaceAll(
              ':',
              '-',
            )}-seed-${String(seed,)}.json`,
        );
        // oxlint-disable-next-line eslint/no-await-in-loop -- runs once, right before the campaign throws.
        await writeFile(
          recordPath,
          `${JSON.stringify(
            {
              file,
              numRuns,
              output: outcome.output,
              round,
              seed,
              exit: outcome.exit,
            },
            undefined,
            2,
          )}\n`,
        );
        console.error(`Campaign failed in round ${String(round,)} with seed ${String(seed,)} in ${file}:`,);
        console.error(`Smallest failing input and output:\n${outcome.output}`,);
        console.error(`Replay record written to ${recordPath}`,);
        throw new CampaignFailureError(recordPath,);
      }
    }
    console.log(`round ${String(round,)} passed (seed ${String(seed,)})`,);
    if ((roundLimit !== NO_ROUND_LIMIT) && (round >= roundLimit)) {
      console.log(`Campaign ended after ${String(round,)} ${round === 1 ? 'round' : 'rounds'} passed`,);
      return;
    }
  }
  throw new Error('Campaign exhausted Number.MAX_SAFE_INTEGER rounds',);
}

if (import.meta.main)
  await runCampaign();

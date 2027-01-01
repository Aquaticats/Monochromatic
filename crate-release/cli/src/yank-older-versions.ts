/**
 The last step of a release that went to crates.io: every older version of the crate is yanked, one after another, with
 the `cargo login` of the person who waits for the release. The publish workflow cannot do it: crates.io takes a yank
 only from an API token with the yank scope or from a signed-in browser, never from the token of trusted publishing
 (`src/controllers/version/update.rs` and `src/auth.rs` of `rust-lang/crates.io` at `3965bae7ee`, read 2026-12-25).

 @module
 */

import {
  curlProgram,
  exactPinPrefix,
  failureExitCode,
  indexLooks,
  indexMissingAnswer,
  millisecondsPerSecond,
} from './constants.ts';
import type { WaitRunner, } from './follow-run.ts';
import {
  type Lookup,
  missingValue,
} from './lookup.ts';
import {
  type IndexedVersion,
  olderOfferedVersions,
  parseCrateIndex,
  pinOnYankedVersion,
  stableVersionLeftOnOffer,
} from './older-versions-on-crates-io.ts';
import { describeDuration, } from './publish-results.ts';
import { buildCratesIoIndexArguments, } from './service-arguments.ts';
import {
  type YankInput,
  type YankOptions,
  yankVersion,
} from './yank-one-version.ts';

//region Reading the index

/**
 Ask the crates.io index for every version of a crate.

 @param input - options and program runner

 @param crateName - crate to ask about

 @returns the versions, or a miss that carries what curl or the index said

 @example
 ```ts
 await readIndex({ input, crateName: 'monochromatic-jsonc-edit' });
 ```
 */
async function readIndex({
  input,
  crateName,
}: {
  readonly input: YankInput;
  readonly crateName: string;
}): Promise<Lookup<readonly IndexedVersion[]>> {
  /**
   How curl ended.
   */
  const answer = await input.run({
    program: curlProgram,
    args: buildCratesIoIndexArguments({
      crateName,
      userAgent: input.options
        .userAgent,
      maxTimeSeconds: input.options
        .maxTimeSeconds,
    }),
    cwd: input.options
      .root,
  });
  if (answer.status === 0)
    return parseCrateIndex(answer.stdout);
  /**
   What curl said of the failure.
   */
  const said = answer.stderr
    .trim();
  return missingValue(said === '' ? `curl exited with status ${String(answer.status)}` : said);
}

/**
 Wait until the index offers the released version, looking a bounded number of times.

 Nothing is yanked before that, so the crate is never left without a version a new project can take.

 @param input - options, program runner, sleeper and printer

 @param look - number of this look, from one

 @returns every version of the crate, or a miss that says why nothing may be yanked

 @example
 ```ts
 await indexOfferingTheRelease({ input, look: 1 });
 ```
 */
async function indexOfferingTheRelease({
  input,
  look,
}: {
  readonly input: YankInput;
  readonly look: number;
}): Promise<Lookup<readonly IndexedVersion[]>> {
  /**
   Crate and version released, and the time between two looks.
   */
  const {
    crateName,
    version,
    pollIntervalSeconds
  } = input.options;
  /**
   What the index lists now.
   */
  const index = await readIndex({
    input,
    crateName
  });
  /**
   The released version, once the index lists it.
   */
  const released = index.found
    ? index.value
      .find(function isReleased(listed) {
        return listed.version === version;
      })
    : undefined;
  if (released !== undefined)
    return released.yanked
      ? missingValue(`${crateName} ${version} is itself yanked, so yanking the older versions would leave none to take`)
      : index;
  /**
   Why this look settled nothing.
   */
  const reason = index.found ? `the crates.io index does not list ${crateName} ${version}` : `the crates.io index could not be read: ${index.reason}`;
  if (look >= indexLooks)
    return missingValue(reason);
  input.print(`${reason}; asking again in ${describeDuration(pollIntervalSeconds)}`);
  await input.sleep(pollIntervalSeconds * millisecondsPerSecond);
  return await indexOfferingTheRelease({
    input,
    look: look + 1
  });
}

//endregion Reading the index

//region Every older version

/**
 Yank versions one after another, and stop at the first one cargo cannot yank.

 @param input - options, program runner, sleeper, printer and clock

 @param older - versions to yank, in order

 @returns the versions crates.io still offers, empty when every yank went through

 @example
 ```ts
 await yankInOrder({ input, older: ['0.1.0', '0.1.1'] });
 ```
 */
async function yankInOrder({
  input,
  older,
}: {
  readonly input: YankInput;
  readonly older: readonly string[];
}): Promise<readonly string[]> {
  /**
   Seconds the yanks have waited for crates.io, as each left it.
   */
  const waited: number[] = [];
  for (const [position, version] of older.entries()) {
    /**
     How this yank ended.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- crates.io counts the yanks of an account, so each waits for the one before it.
    const end = await yankVersion({
      input,
      version,
      waitedSeconds: waited.at(-1) ?? 0
    });
    if (!end.yanked)
      return older.slice(position);
    waited.push(end.waitedSeconds);
  }
  return [];
}

/**
 Name each crate of this repository whose newest version on crates.io still pins a version that is yanked now. It is the
 one to release next: a project without a lock file cannot take it until then. Our crates pin each other, and both sides
 are kept up to date (the owner on 2026-12-25).

 @param input - options, program runner and printer

 @param dependents - crates of the registry that pin the released one

 @param yanked - yanked versions of the released crate

 @example
 ```ts
 await reportPinsOnYankedVersions({ input, dependents: ['b'], yanked: new Set(['0.1.0']) });
 ```
 */
async function reportPinsOnYankedVersions({
  input,
  dependents,
  yanked,
}: {
  readonly input: YankInput;
  readonly dependents: readonly string[];
  readonly yanked: ReadonlySet<string>;
}): Promise<void> {
  /**
   Crate and version released.
   */
  const {
    crateName,
    version
  } = input.options;
  for (const dependent of dependents) {
    /**
     Every version of the crate that builds on the released one.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one question at a time, so the lines keep the registry's order.
    const index = await readIndex({
      input,
      crateName: dependent
    });
    if (!index.found) {
      // A crate that never went to crates.io has no index file.
      if (!index.reason
        .includes(indexMissingAnswer))
        input.print(`could not check whether ${dependent} still asks for a yanked ${crateName}: ${index.reason}`);
      continue;
    }
    /**
     The pin its newest version holds on a yanked version.
     */
    const pin = pinOnYankedVersion({
      versions: index.value,
      crateName,
      yanked
    });
    if (!pin.found)
      continue;
    /**
     The version that holds the pin, and what it pins.
     */
    const {
      holder,
      pinned
    } = pin.value;
    input.print(
      `${dependent} ${holder} still asks for ${crateName} ${exactPinPrefix}${pinned}, which is yanked now, so cargo takes it only with a lock file that names that version. Release ${dependent} next, so that it asks for ${crateName} ${version}`,
    );
  }
}

/**
 Yank every older version of a crate whose new version is out, unless the registry says they stay.

 A yanked version stays on crates.io, and a lock file that names it keeps working; a new project no longer gets it. The
 versions are read from the crates.io index, and nothing is yanked before the index offers the new one. A version that is
 yanked already is left alone, so running the wait again finishes what an earlier run could not.

 @param options - the crate, its new version and what the registry says of its older ones

 @param run - runs a program call and reports its status and output

 @param sleep - waits the given milliseconds

 @param print - prints one line

 @param now - tells the time in milliseconds

 @returns zero when no older version is offered any more or they stay, the failure status otherwise

 @example
 ```ts
 await yankOlderVersions({ options, run, sleep, print: console.log });
 ```
 */
export async function yankOlderVersions({
  options,
  run,
  sleep,
  print,
  now = Date.now,
}: {
  readonly options: YankOptions;
  readonly run: WaitRunner;
  readonly sleep: (milliseconds: number) => Promise<void>;
  readonly print: (line: string) => void;
  readonly now?: () => number;
}): Promise<number> {
  /**
   The crate, its new version and the rule for its older ones.
   */
  const {
    crateName,
    version,
    olderVersions: rule
  } = options;
  if (!rule.yanked) {
    print(`older versions of ${crateName} stay on crates.io: ${rule.reason}`);
    return 0;
  }
  /**
   What every step below works with.
   */
  const input: YankInput = {
    options,
    run,
    sleep,
    print,
    now
  };
  /**
   Every version of the crate, once the index offers the new one.
   */
  const index = await indexOfferingTheRelease({
    input,
    look: 1
  });
  if (!index.found) {
    print(`YANK FAILED: ${crateName} ${version} is published and no older version was yanked, because ${index.reason}. Run this command again to yank them.`);
    return failureExitCode;
  }
  /**
   The stable version a release candidate leaves on offer.
   */
  const stable = stableVersionLeftOnOffer({
    versions: index.value,
    released: version
  });
  if (stable.found)
    print(`${crateName} ${stable.value} stays on offer: a release candidate leaves the newest stable version, and the next stable release yanks it`);
  /**
   The versions to yank, the oldest first.
   */
  const older = olderOfferedVersions({
    versions: index.value,
    released: version
  });
  if (older.length === 0) {
    print(`crates.io offers no older version of ${crateName} to yank`);
    return 0;
  }
  /**
   What crates.io still offers of them after the yanks.
   */
  const left = await yankInOrder({
    input,
    older
  });
  if (left.length > 0) {
    print(`YANK FAILED: ${crateName} ${version} is published, and crates.io still offers ${left.join(', ')}. Run this command again once cargo can yank. A token that may do so comes from https://crates.io/settings/tokens with the yank scope, and cargo keeps it with: cargo login`);
    return failureExitCode;
  }
  await reportPinsOnYankedVersions({
    input,
    dependents: rule.dependents,
    yanked: new Set([
      ...older,
      ...index.value
        .filter(function wasYanked(listed) {
          return listed.yanked;
        })
        .map(function versionOf(listed) {
          return listed.version;
        }),
    ]),
  });
  return 0;
}

//endregion Every older version

/**
 The record that says one crate's tests passed in this run, on the commit this run publishes, and the refusal of an upload
 or a release without it.

 The publish workflow's test job writes it, as the artifact `tested.<crate>`; the crate's publish job and release job
 download it and ask {@link requireTestedRecord}. A crate whose tests did not run has no record, so nothing of it is
 attested, uploaded or released. An alpha waits for no extra work, so it has no test job and is published without a
 record, unless the crate's registry entry says its alphas need their tests, in which case its release job requires the
 record. Two other kinds of crate are published all the same, and each step that publishes one says so: a crate no hosted
 runner can test, whose record says why, and a crate the registry names in `notTestedBecause`, which has no test job and
 no record.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failWith,
  pathFacts,
  requiredEnvironment,
  say,
} from './github-actions-step-support.ts';
import {
  legFlag,
  legText,
  type Leg,
} from './crate-release-leg.ts';

/**
 Environment variable that names the folder the record was downloaded into.
 */
export const TESTED_FOLDER_VARIABLE = 'TESTED';

/**
 Environment variable that names the folder the speed record was downloaded into.
 */
export const SPEED_TESTED_FOLDER_VARIABLE = 'SPEED_TESTED';

/**
 Environment variable GitHub sets to the commit the run was started on.
 */
const COMMIT_VARIABLE = 'GITHUB_SHA';

/**
 Folder under `RUNNER_TEMP` the test job writes the record into, which its upload step takes.
 */
const RECORD_FOLDER = 'tested';

/**
 Folder under `RUNNER_TEMP` the speed job writes the record into, which its upload step takes.
 */
const SPEED_RECORD_FOLDER = 'speed';

/**
 The second line of the record of a crate whose tests passed.
 */
const PASSED = 'passed';

/**
 The start of the second line of the record of a crate no hosted runner can test; the reason follows.
 */
const NOT_TESTED = 'not tested: ';

/**
 Writes the record the test job uploads.

 @param crate - Crate name, which is the file's name

 @param notTestedBecause - Why no hosted runner can test the crate, empty when its tests passed

 @returns The path written

 @example
 ```ts
 await writeTestedRecord({ crate: 'a', notTestedBecause: '', },);
 ```
 */
export async function writeTestedRecord(
  {
    crate,
    notTestedBecause,
  }: {
    readonly crate: string;
    readonly notTestedBecause: string;
  },
): Promise<string> {
  /**
   Folder the upload step takes the file from.
   */
  const folder = join(
    requiredEnvironment('RUNNER_TEMP',),
    RECORD_FOLDER,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The record's path.
   */
  const path = join(
    folder,
    crate,
  );
  await writeFile(
    path,
    `${requiredEnvironment(COMMIT_VARIABLE,)}\n${notTestedBecause === '' ? PASSED : `${NOT_TESTED}${notTestedBecause}`}\n`,
  );
  return path;
}

/**
 Writes the record the speed job uploads when every speed task of the crate passed.

 @param crate - Crate name, which is the file's name

 @returns The path written

 @example
 ```ts
 await writeSpeedRecord({ crate: 'a', },);
 ```
 */
export async function writeSpeedRecord({ crate, }: { readonly crate: string; },): Promise<string> {
  /**
   Folder the upload step takes the file from.
   */
  const folder = join(
    requiredEnvironment('RUNNER_TEMP',),
    SPEED_RECORD_FOLDER,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The record's path.
   */
  const path = join(
    folder,
    crate,
  );
  await writeFile(
    path,
    `${requiredEnvironment(COMMIT_VARIABLE,)}
${PASSED}
`,
  );
  return path;
}

/**
 Ends the step unless the crate's tests passed in this run on this commit, or the version or the crate is one that is
 published without that, which the step then says in its log, as a warning of the run for any version but an alpha.

 @param leg - The job's matrix entry, with `crate`, `version`, `alpha`, `requiresTestPass` and `notTestedBecause`

 @param deed - What happens to the crate next, as the messages say it: `uploaded` or `released`

 @throws {@link StepExitError} With status 1 when there is no record, or it is of another commit

 @example
 ```ts
 await requireTestedRecord({ leg: readLeg(), deed: 'uploaded', },);
 ```
 */
export async function requireTestedRecord(
  {
    leg,
    deed,
  }: {
    readonly leg: Leg;
    readonly deed: 'uploaded' | 'released';
  },
): Promise<void> {
  /**
   Crate about to be published.
   */
  const crate = legText({
    leg,
    key: 'crate',
  },);
  /**
   Its version.
   */
  const version = legText({
    leg,
    key: 'version',
  },);
  // The detect job read this from the version with the function that decides the release command's cargo check; the
  // step programs run without the workspace packages that function needs, and no version is read a second time.
  if (legFlag({
    leg,
    key: 'alpha',
  },) && (!legFlag({
    leg,
    key: 'requiresTestPass',
  },))) {
    say(`${crate} ${version} is not tested here, because an alpha waits for no extra work; the push checks test the crate on main when its version changes.`,);
    return;
  }
  /**
   Why the registry has this crate published without a test run here, empty for every other crate.
   */
  const registryReason = legText({
    leg,
    key: 'notTestedBecause',
  },);
  if (registryReason !== '') {
    sayNotTested({
      crate,
      version,
      deed,
      reason: registryReason,
    },);
    return;
  }
  /**
   The record the test job uploaded.
   */
  const record = join(
    requiredEnvironment(TESTED_FOLDER_VARIABLE,),
    crate,
  );
  if (!(await pathFacts(record,)).isFile)
    failWith({
      message: `::error::${crate} ${version} is ${deed} only after its tests passed in this run, and this run holds no record of that. The log of the job test-crate (${crate}) says why; run the failed jobs again.`,
      status: 1,
    },);
  /**
   The commit the record names and what it says of the tests.
   */
  const [commit, verdict = '',] = (await readFile(
    record,
    'utf8',
  )).split('\n',);
  /**
   The commit this run publishes.
   */
  const published = requiredEnvironment(COMMIT_VARIABLE,);
  if (commit !== published)
    failWith({
      message: `::error::${crate} ${version} is ${deed} only after its tests passed on the commit that is published, ${published}, and the record of its tests names ${String(commit,)}.`,
      status: 1,
    },);
  if (verdict.startsWith(NOT_TESTED,)) {
    sayNotTested({
      crate,
      version,
      deed,
      reason: verdict.slice(NOT_TESTED.length,),
    },);
    return;
  }
  if (verdict !== PASSED)
    failWith({
      message: `::error::${crate} ${version} is ${deed} only after its tests passed, and the record of its tests says ${JSON.stringify(verdict,)}.`,
      status: 1,
    },);
  say(`The tests of ${crate} passed in this run on ${published}.`,);
}

/**
 Ends the step unless the crate's speed tests passed in this run on this commit, where the crate has a speed job of its
 own.

 @param leg - The job's matrix entry, with `crate`, `version` and `requiresSpeedPass`

 @param deed - What happens to the crate next, as the messages say it: `uploaded` or `released`

 @throws {@link StepExitError} With status 1 when there is no speed record, or it is of another commit

 @example
 ```ts
 await requireSpeedRecord({ leg: readLeg(), deed: 'uploaded', },);
 ```
 */
export async function requireSpeedRecord({
  leg,
  deed,
}: {
  readonly leg: Leg;
  readonly deed: 'uploaded' | 'released';
},): Promise<void> {
  if (!legFlag({
    leg,
    key: 'requiresSpeedPass',
  },)) return;
  /**
   Crate about to be published.
   */
  const crate = legText({
    leg,
    key: 'crate',
  },);
  /**
   Its version.
   */
  const version = legText({
    leg,
    key: 'version',
  },);
  /**
   The record the speed job uploaded.
   */
  const record = join(
    requiredEnvironment(SPEED_TESTED_FOLDER_VARIABLE,),
    crate,
  );
  if (!(await pathFacts(record,)).isFile)
    failWith({
      message: `::error::${crate} ${version} is ${deed} only after its speed tests passed in this run, and this run holds no record of that. The log of the job speed-crate (${crate}) says why; run the failed jobs again.`,
      status: 1,
    },);
  /**
   The commit the record names and what it says of the speed tests.
   */
  const [commit, verdict = '',] = (await readFile(
    record,
    'utf8',
  )).split('\n',);
  /**
   The commit this run publishes.
   */
  const published = requiredEnvironment(COMMIT_VARIABLE,);
  if (commit !== published)
    failWith({
      message: `::error::${crate} ${version} is ${deed} only after its speed tests passed on the commit that is published, ${published}, and the record of its speed tests names ${String(commit,)}.`,
      status: 1,
    },);
  if (verdict !== PASSED)
    failWith({
      message: `::error::${crate} ${version} is ${deed} only after its speed tests passed, and the record of its speed tests says ${JSON.stringify(verdict,)}.`,
      status: 1,
    },);
  say(`The speed tests of ${crate} passed in this run on ${published}.`,);
}

/**
 Says as a warning of the run that a crate is published without its tests having run here.

 @param crate - Crate about to be published

 @param version - Its version

 @param deed - What happens to it next

 @param reason - Why its tests did not run

 @example
 ```ts
 sayNotTested({ crate: 'a', version: '1.0.0', deed: 'uploaded', reason: 'it runs on Windows', },);
 ```
 */
function sayNotTested(
  {
    crate,
    version,
    deed,
    reason,
  }: {
    readonly crate: string;
    readonly version: string;
    readonly deed: 'uploaded' | 'released';
    readonly reason: string;
  },
): void {
  say(`::warning::${crate} ${version} is ${deed} NOT TESTED by this run: ${reason}`,);
}

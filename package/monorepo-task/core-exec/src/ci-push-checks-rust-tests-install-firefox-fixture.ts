/**
 The disposable runner for the tests of the Firefox install of the Rust tests prepare-runner step: a stand-in `gpg`, a
 stand-in `sudo`, an optional stand-in `firefox`, and the fixture's `curl` answering the signing key.

 The stand-in `gpg` emits GnuPG colon-format `pub` and `fpr` records, the shape `primaryFingerprintsFromGpg` reads
 (`music-player-release-public-flatpak-signing-keys.ts:103`). The stand-in `sudo` records what it is asked and changes
 nothing. Each run gets `PATH` holding only the fixture's programs, so a real `firefox` on the machine running the tests
 cannot hide a missing one.

 @module
 */

import {
  dirname,
  join,
} from 'node:path';

import {
  FAKE_RECORD_DIRECTORY_VARIABLE,
} from './github-actions-step-fixture-fake-tools.ts';
import { readIfPresent, } from './github-actions-step-fixture-process.ts';
import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';
import {
  FIREFOX_SIGNING_KEY_FINGERPRINT,
  FIREFOX_SIGNING_KEY_URL,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

/**
 The prepare-runner program under test.
 */
const PROGRAM = join(
  import.meta.dirname,
  'ci-push-checks-rust-tests-prepare-runner.ts',
);

/**
 A crate whose tests need Firefox.
 */
export const FIREFOX_CRATE = 'package/nested-wayland-session/cli';

/**
 A crate whose tests need no Firefox.
 */
export const OTHER_CRATE = 'package/async-prompt/cli';

/**
 Record file of this fixture's stand-in `gpg` and `sudo` programs.
 */
const CALLS_FILE = 'firefox-calls.jsonl';

/**
 Fingerprint of a different key, made distinct from Mozilla's documented one.
 */
export const WRONG_FINGERPRINT: string = 'A'.repeat(FIREFOX_SIGNING_KEY_FINGERPRINT.length,);

/**
 Stand-in `firefox`, answering that a Firefox is already on `PATH`.
 */
export const FAKE_FIREFOX_SOURCE = 'process.exit(0);\n';

/**
 One recorded stand-in call.
 */
export type StandInCall = {
  readonly program: string;
  readonly args: readonly string[];
};

/**
 Stand-in `gpg`: records its arguments and lists one primary key fingerprint.
 */
const FAKE_GPG_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, '${CALLS_FILE}'), JSON.stringify({ program: 'gpg', args }) + '\\n');
if (process.env.FAKE_GPG_EXIT !== undefined) process.exit(Number(process.env.FAKE_GPG_EXIT));
const fingerprint = process.env.FAKE_GPG_FINGERPRINT ?? '${FIREFOX_SIGNING_KEY_FINGERPRINT}';
process.stdout.write('pub:-:4096:1:ABCDEF:1:0:::-:\\nfpr:::::::::' + fingerprint + ':\\n');
`;

/**
 Stand-in `sudo`: records its arguments and succeeds.
 */
const FAKE_SUDO_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, '${CALLS_FILE}'), JSON.stringify({ program: 'sudo', args }) + '\\n');
`;

/**
 The programs folder of a fixture, which comes first on its `PATH`.

 @param fixture - Disposable runner

 @returns the folder holding the fixture's stand-ins

 @example
 ```ts
 const programs = programsOf({ fixture, },);
 ```
 */
function programsOf({ fixture, }: { readonly fixture: StepFixture; },): string {
  return join(
    dirname(fixture.records,),
    'programs',
  );
}

/**
 The fixture with its stand-in `gpg` and `sudo`, and its `curl` answering the signing key.

 @param keyStatus - Status the fixture's curl answers the signing key address with
 @param keyBody - Body the fixture's curl answers the signing key address with

 @returns the disposable runner

 @example
 ```ts
 await using fixture = await prepareFixture();
 ```
 */
export async function prepareFixture({
  keyStatus = 200,
  keyBody = 'fake signing key',
}: {
  readonly keyStatus?: number;
  readonly keyBody?: string;
} = {},): Promise<StepFixture> {
  /**
   The disposable runner.
   */
  const fixture = await createStepFixture();
  await Promise.all([
    fixture.writeProgram({
      name: 'gpg',
      source: FAKE_GPG_SOURCE,
    },),
    fixture.writeProgram({
      name: 'sudo',
      source: FAKE_SUDO_SOURCE,
    },),
  ],);
  await fixture.answerCurl([{
    urlIncludes: FIREFOX_SIGNING_KEY_URL,
    status: keyStatus,
    body: keyBody,
  },],);
  return fixture;
}

/**
 Runs the prepare-runner program for one leg.

 @param fixture - Disposable runner
 @param packages - Crate folders the leg names
 @param env - Extra environment variables for the step

 @returns what the step left

 @example
 ```ts
 const run = await runPrepareRunner({ fixture, packages: FIREFOX_CRATE, });
 ```
 */
export async function runPrepareRunner({
  fixture,
  packages,
  env = {},
}: {
  readonly fixture: StepFixture;
  readonly packages: string;
  readonly env?: Readonly<Record<string, string>>;
},): Promise<StepRun> {
  return await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
    ],
    env: {
      PACKAGES: packages,
      PATH: programsOf({ fixture, },),
      ...env,
    },
  },);
}

/**
 Reads JSON line records from a fixture's record folder.

 @param fixture - Disposable runner

 @param name - Record file name

 @returns one parsed value per line, none when the file is absent

 @example
 ```ts
 const calls = await recordedCalls({ fixture, name: 'firefox-calls.jsonl', });
 ```
 */
export async function recordedCalls({
  fixture,
  name,
}: {
  readonly fixture: StepFixture;
  readonly name: string;
}): Promise<readonly unknown[]> {
  /**
   The file's text, empty when nothing recorded it.
   */
  const text = await readIfPresent(join(
    fixture.records,
    name,
  ),);
  return text.split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,): unknown {
      return JSON.parse(line,) as unknown;
    },);
}

/**
 The stand-in calls recorded in the shared call file.

 @param fixture - Disposable runner

 @returns the gpg and sudo calls in order

 @example
 ```ts
 const calls = await standInCalls(fixture,);
 ```
 */
export async function standInCalls(fixture: StepFixture,): Promise<readonly StandInCall[]> {
  /**
   The parsed JSON lines of the shared call file.
   */
  const records = await recordedCalls({
    fixture,
    name: CALLS_FILE,
  },);
  return records.flatMap(function callOf(value: unknown,): readonly StandInCall[] {
    /**
     The call this line holds, when it is one.
     */
    const call = standInCallOf(value,);
    return call === undefined ? [] : [call,];
  },);
}

/**
 Narrows one recorded JSON value to a stand-in call.

 @param value - Parsed JSON line

 @returns the call, or nothing when the line is not one

 @example
 ```ts
 const call = standInCallOf({ program: 'gpg', args: [], });
 ```
 */
function standInCallOf(value: unknown,): StandInCall | undefined {
  if (((typeof value) !== 'object') || (value === null)) return undefined;
  if ((!('program' in value)) || (!('args' in value))) return undefined;
  /**
   The recorded program name.
   */
  const program = Reflect.get(
    value,
    'program',
  );
  /**
   The recorded argument list.
   */
  const args = Reflect.get(
    value,
    'args',
  );
  if (((typeof program) !== 'string') || (!Array.isArray(args,))) return undefined;
  /**
   The arguments that are strings.
   */
  const words = args.filter(function isWord(word: unknown,): word is string {
    return (typeof word) === 'string';
  },);
  if (words.length !== args.length) return undefined;
  return {
    program,
    args: words,
  };
}

/**
 The `sudo` argument lists, none when it never ran.

 @param calls - Recorded stand-in calls

 @returns one argument list per sudo call, in order

 @example
 ```ts
 const lists = sudoCallsOf(calls,);
 ```
 */
export function sudoCallsOf(calls: readonly StandInCall[],): readonly (readonly string[])[] {
  return calls
    .filter(function isSudo(call: StandInCall,): boolean {
      return call.program === 'sudo';
    },)
    .map(function argsOf(call: StandInCall,): readonly string[] {
      return call.args;
    },);
}

/**
 Whether any sudo call installs something or asks APT to act.

 @param sudoCalls - The recorded sudo argument lists

 @returns whether one installs or runs apt-get

 @example
 ```ts
 const touched = sudoTouchedPackages(sudoCalls,);
 ```
 */
export function sudoTouchedPackages(sudoCalls: readonly (readonly string[])[]): boolean {
  return sudoCalls.some(function changesSystem(args: readonly string[],): boolean {
    return (args[0] === 'install') || (args[0] === 'apt-get');
  },);
}

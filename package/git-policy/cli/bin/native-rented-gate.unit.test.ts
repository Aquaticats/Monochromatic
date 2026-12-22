/**
 The two calls a round makes of a rented gate that are decided before a machine is reached or just after it is accepted:
 a `checks` call on a machine that holds no tree, and the round's machine-name prefix given by the call.

 Both were defects found by rounds that used the gate on 2026-12-01 (issue 6852). `checksScriptOf` began with a `cd` into
 a tree only a `gate` call had ever laid down, and the prefix its machines began with was the constant
 `RENTED_GATE_NAME_PREFIX` in `bin/native-rented-gate-options.ts`, which every round edited and put back. The controls here
 are the package's stand-in `mvm` (`bin/stand-in-mvm-for-tests.ts`): the step file a `checks` call pushes is read back from
 the fixture's own log folder, and the calls a gate makes are read from the stand-in's record.

 A third group is the image the gate's machine is made from (issue 6855): what word the recipe's `create` step is given,
 and the two lines a call prints about what it made. The kernel release in that group is the stand-in's own answer and
 never a claim about a real provider.

 A fourth group is the backend a gate call names (issue 6894): each of the call's three actions, run with `--backend` and
 with no `MVM_BACKEND` in the child's environment, against a machine whose folder is a stand-in
 (`bin/stand-in-mvm-that-runs-in-a-folder-for-tests.ts`), and the same call with the backend named in neither place. The
 recipe's own driver is a stand-in of the case's (`writeTheRecipeStandIn`), because its `create` step rents a machine and
 its words are what a case reads back.

 That group's first pair was red on `main` at `7fc95be9ec` because the flag stands first on the README's own line and a
 step read the environment for itself: `runArguments` (`bin/mvm-guest-options.ts`) reads a command line's first word as the
 step, so `--backend` was in no `values` entry and `guestBackend()` fell through to a variable nothing set. The cases are
 the control that keeps every step handed the record the call resolved.

 No claim about the real provider rests on these controls. The line a failed listing answers with is copied from
 `doc/a-provider-500-on-a-rented-machines-push-is-reported-as-a-step-that-exited-1.md`, the sentence a backendless call is
 refused with is copied from `bin/mvm-guest-backend.ts`, and every other answer is the stand-in's own shape.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  shellQuote,
} from './mvm-guest-command-line.ts';
import {
  GUEST_BACKENDS,
  GUEST_BACKEND_ENV_VAR,
} from './mvm-guest-backend.ts';
import {
  RENTED_REPOSITORY_DIR,
} from './native-rented-machine-command.ts';
import {
  RentedMachineError,
} from './native-rented-machine-error.ts';
import {
  gateMachineCreateWords,
  gateMachineImageLineOf,
  gateMachineKernelLineOf,
  RENTED_GATE_GCLOUD_GUEST_IMAGE,
  RENTED_GATE_GUEST_IMAGE,
} from './native-rented-gate-machine-image.ts';
import {
  gateFlavorVerdict,
  gateMachineSizeWords,
  gateMachineVcpusOf,
  ovhFlavorInEffect,
  RENTED_GATE_BEAM_VCPUS,
  RENTED_GATE_DEFAULT_OVH_FLAVOR,
  RENTED_GATE_GCLOUD_VCPUS,
  RENTED_GATE_MEMORY_GIB,
  RENTED_GATE_VCPUS,
} from './native-rented-gate-machine-size.ts';
import {
  DEFAULT_CHECKS_DEADLINE_SECONDS,
  rentedGateOptionsOf,
} from './native-rented-gate-options.ts';
import {
  GATE_SNAPSHOT_ARCHIVE,
} from './native-rented-gate-snapshot.ts';
import {
  createGateScratchDirectory,
} from './stand-in-gate-programs-for-tests.ts';
import {
  createMvmFolderMachineStandIn,
} from './stand-in-mvm-that-runs-in-a-folder-for-tests.ts';
import {
  createMvmStandIn,
  runAStandInDriver,
  standInCalls,
  standInRecord,
  type StandInAnswer,
} from './stand-in-mvm-for-tests.ts';
import {
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';

/**
 The round's own prefix a case gives its gate call, which is no constant of any source file: the call's words are the
 only place it stands.
 */
const CALL_PREFIX = 'zb-';

/**
 The machine a case's gate call names, which begins with {@link CALL_PREFIX}.
 */
const CALL_NAME = 'zb-r1';

/**
 A second machine of the call's own prefix, so a destroy case reads that the round's prefix is what a destroy ends and not
 the one name the call was given.
 */
const ANOTHER_CALL_NAME = 'zb-r2';

/**
 The two lowercase Latin letters the round's prefix holds, which is the word `--prefix` takes besides the hyphen.
 */
const THE_ROUNDS_LETTERS = 'zb';

/**
 A `--prefix` word of four characters, which bounds nothing: the destroy reads `zb-` out of the machine's own name and ends
 every machine of it, so a call that gave this word used to end a machine of the round the caller did not name.
 */
const A_LONGER_PREFIX_WORD = 'zb-r';

/**
 The column `mvm list` pads each name to, which is `NAME_COL_WIDTH` in `package/mvm/cli/src/cli.ts:275`.
 */
const LISTING_NAME_COLUMN_WIDTH = 24;

/**
 One row of `mvm list`, built the way `mvm list` builds a row: the name padded to the column, a space, and the state
 (`package/mvm/cli/src/cli.ts:313`). Only the first word is read by a listing, so the state this cases writes is the
 backend's own word for a machine that is up.

 @param name - the machine whose name the row carries first

 @returns the row, without its newline

 @example
 ```ts
 listingRowOf({ name: 'zb-r1' }); // 'zb-r1                    active'
 ```
 */
function listingRowOf({ name }: { readonly name: string; }): string {
  return `${name.padEnd(LISTING_NAME_COLUMN_WIDTH,)} active`;
}

/**
 The provider's own line about the instance listing, copied from
 `doc/a-provider-500-on-a-rented-machines-push-is-reported-as-a-step-that-exited-1.md`, where a round typed the same push
 by hand and the real `mvm` printed it on standard error.

 Its producer is `OvhApiError`'s constructor (`package/mvm/cli/src/backend/ovh/api.ts:568`), whose text is
 `OVHcloud ${method} ${path} answered ${status}: ${message}`, and the prefix `mvm: ` is what `cli.ts` writes around a
 caught value (`package/mvm/cli/src/cli.ts:459`).
 */
const PROVIDER_500_LINE = 'mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error';

/**
 The kernel release the stand-in `mvm` answers for `uname --kernel-release`.

 It is no stand-in's invention: it is the release the machine this round made from the catalogue's `Ubuntu 26.04` answered
 on 2026-12-02, kept in this round's `probes-...-ubuntu-26.04.txt`, and no claim about a real machine rests on a case that
 reads it.
 */
const STAND_IN_KERNEL_RELEASE = '7.0.0-28-generic';

/**
 The answer a listing gives when the provider refused it: status 1, with the provider's line on standard error.
 */
const UNREADABLE_LISTING: StandInAnswer = {
  status: 1,
  stderr: `${PROVIDER_500_LINE}\n`,
};

/**
 The flag that names the backend on every guest driver's own command line, as `bin/mvm-guest-backend.ts` spells it on a
 call's own words and on every `mvm` a call starts.
 */
const BACKEND_FLAG = '--backend';

/**
 The backend word a case names with the flag, which is the stand-in machine's own kind: its command needs no root words
 and its `/mnt/shared` is the share `mvm create` mounts, so the machine's words run as this account inside a folder
 (`bin/stand-in-mvm-that-runs-in-a-folder-for-tests.ts`).
 */
const STAND_IN_BACKEND_WORD = 'libvirt';

/**
 The sentence a call that names a backend in neither place is refused with, copied from `bin/mvm-guest-backend.ts`,
 `resolveGuestBackend`, which builds it from the kinds `GUEST_BACKENDS` names and `GUEST_BACKEND_ENV_VAR`.
 */
const NO_BACKEND_SENTENCE
  = 'no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those';

/**
 The line a call prints at the step that makes the machine, copied from
 `bin/native-rented-machine-create-of-the-round.ts`, `makeTheMachineWhenNoneIsListed`, which is the step issue 6894 was
 refused before.
 */
const MAKING_THE_MACHINE_LINE = `git-policy rented machine: making '${CALL_NAME}'`;

/**
 The variable the recipe stand-in this file writes records the words it was given in.
 */
const RECIPE_STAND_IN_CALLS = 'RENTED_GATE_RECIPE_STAND_IN_CALLS';

/**
 The answers a checks case's stand-in gives: the launcher starts the step file, and the follower reads the status line the
 step file would have written last.

 The last answer repeats once a verb's list is spent, so only the two answers the call's own order needs are named.
 */
const CHECKS_ANSWERS: Readonly<Record<string, readonly StandInAnswer[]>> = {
  exec: [
    { status: 0, },
    {
      status: 0,
      stdout: 'DONE=0\n',
    },
  ],
  push: [{ status: 0, },],
};

/**
 The program a case runs to make one `runTheChecks` call, which is the step a `native:rented:gate -- checks` call runs on
 the machine.

 It prints the status the call ended with, and the status the child exits with is the call's own.
 */
const checksDriverProgram = `
const { guestBackend } = await import(new URL('./mvm-guest-backend.ts', process.env.RENTED_GATE_RUN_URL))
const { runTheChecks } = await import(process.env.RENTED_GATE_RUN_URL)
try {
  const status = await runTheChecks({
    chosen: { name: process.env.CALL_NAME, logDir: process.env.LOG_DIR },
    checksDeadlineSeconds: Number(process.env.CHECKS_DEADLINE_SECONDS),
    backend: guestBackend(),
  })
  process.stderr.write('status ' + String(status) + String.fromCharCode(10))
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;

/**
 The program a case runs to make one whole gate call, as `pants --no-pantsd run //package/git-policy/cli:native.rented.gate` makes it.
 */
const gateCallDriverProgram = `
const { main } = await import(process.env.RENTED_GATE_URL)
try {
  process.exitCode = await main({
    argv: process.env.CALL_WORDS.split(' '),
    commitSource: { kind: 'push', reason: 'this fixture names its own commit source' },
  })
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;

/**
 The program a case runs to make one machine with the words a gate call gives the recipe's `create` step, which is the
 step a stand-in `node` records instead of running.
 */
const makingTheGateMachineProgram = `
const { guestBackend } = await import(process.env.GUEST_BACKEND_URL)
const { makeTheMachineWhenNoneIsListed } = await import(process.env.RENTED_MACHINE_URL)
const { gateMachineCreateWords } = await import(process.env.RENTED_GATE_IMAGE_URL)
try {
  const made = await makeTheMachineWhenNoneIsListed({
    chosen: { name: process.env.CALL_NAME, logDir: process.env.LOG_DIR },
    backend: guestBackend(),
    createWords: gateMachineCreateWords({ backend: guestBackend() }),
  })
  process.stderr.write('made ' + String(made) + String.fromCharCode(10))
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;

/**
 The program a case runs to read the kernel release of a machine through the stand-in `mvm`, and to print the line a gate
 call prints for it.
 */
const readingTheKernelReleaseProgram = `
const { guestBackend } = await import(new URL('./mvm-guest-backend.ts', process.env.RENTED_GATE_IMAGE_URL))
const { readTheMachinesKernelRelease, gateMachineKernelLineOf } = await import(process.env.RENTED_GATE_IMAGE_URL)
try {
  const release = await readTheMachinesKernelRelease({
    chosen: { name: process.env.CALL_NAME, logDir: process.env.LOG_DIR },
    backend: guestBackend(),
  })
  process.stderr.write(gateMachineKernelLineOf({ release }) + String.fromCharCode(10))
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;

/**
 The module a case's child reads the backend record from, taken from this file's own folder, so a child of a case hands
 the backend its own process names rather than a step reading one for itself.

 @returns the URL of the module holding the backend records

 @example
 ```ts
 guestBackendModuleUrl();
 ```
 */
function guestBackendModuleUrl(): string {
  return `file://${join(import.meta.dirname, 'mvm-guest-backend.ts',)}`;
}

/**
 The module a checks case's child imports, taken from this file's own folder so a case never depends on the directory it
 started in.

 @returns the URL of the module holding the checks step

 @example
 ```ts
 gateRunModuleUrl();
 ```
 */
function gateRunModuleUrl(): string {
  return `file://${join(import.meta.dirname, 'native-rented-gate-run.ts',)}`;
}

/**
 The module a whole-call case's child imports, taken from this file's own folder.

 @returns the URL of the gate's own entry module

 @example
 ```ts
 gateModuleUrl();
 ```
 */
function gateModuleUrl(): string {
  return `file://${join(import.meta.dirname, 'native-rented-gate.ts',)}`;
}

/**
 The module the shared rented-machine route's own entry lives in, taken from this file's own folder.

 @returns the URL of the module that names `makeTheMachineWhenNoneIsListed`, which the gate's call makes its machine
 through

 @example
 ```ts
 rentedMachineModuleUrl();
 ```
 */
function rentedMachineModuleUrl(): string {
  return `file://${join(import.meta.dirname, 'native-rented-machine.ts',)}`;
}

/**
 The module a gate machine's image is chosen in, taken from this file's own folder.

 @returns the URL of the module holding the image's name and the reads about it

 @example
 ```ts
 gateMachineImageModuleUrl();
 ```
 */
function gateMachineImageModuleUrl(): string {
  return `file://${join(import.meta.dirname, 'native-rented-gate-machine-image.ts',)}`;
}

/**
 The words the stand-in `node` recorded for the recipe's `create` step, one list per call.

 @param path - the record's own path

 @returns each recorded call's words, in the order the stand-in wrote them

 @example
 ```ts
 const calls = await recipeCallsOf({ path: standIn.recipeCallsPath });
 ```
 */
async function recipeCallsOf({ path }: { readonly path: string; }): Promise<readonly (readonly string[])[]> {
  return (await standInRecord({ path, },)).split('\n',)
    .filter(function isNotEmpty(line: string,): boolean {
      return line !== '';
    },)
    .map(function parsed(line: string,): readonly string[] {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 The step file one checks call pushed, read out of the fixture's own log folder.

 The folder holds the two files the launcher needs, and each is named after the log it runs; the step file is the one
 ending in `.step.sh`.

 @param logDirectory - the folder the call wrote its launcher files in

 @returns the whole text of the step file

 @throws Error when the folder holds no step file, which is no fixture this case made

 @example
 ```ts
 const script = await pushedStepScriptOf({ logDirectory: scratch.path });
 ```
 */
async function pushedStepScriptOf({ logDirectory }: { readonly logDirectory: string; }): Promise<string> {
  /**
   Every name the call left in its log folder.
   */
  const names = await readdir(logDirectory,);
  /**
   The step file's own name, absent when the call pushed no step file.
   */
  const stepName = names.find(function isTheStep(name: string,): boolean {
    return name.endsWith('.step.sh',);
  },);
  if (stepName === undefined)
    throw new Error(`the call left no step file in ${logDirectory}: it holds ${names.join(', ',)}`);
  return await readFile(
    join(
      logDirectory,
      stepName,
    ),
    'utf8',
  );
}

/**
 The place a line holds in a script, or `-1` for a script that holds none.

 @param script - the whole script

 @param line - the line to find

 @returns the character place the line begins at, `-1` when the script holds no such line

 @example
 ```ts
 placeOf({ script, line: 'tar --extract' });
 ```
 */
function placeOf({
  script,
  line,
}: {
  readonly script: string;
  readonly line: string;
},): number {
  return script.indexOf(line,);
}

/**
 One line of the script as the launcher's own shell reads it, which is the script quoted whole into the `sh -ec` word.

 The step file holds the guest command line, and the script is one single-quoted word of it: every quote the script holds
 arrives escaped, so a case looks for a line the way the producer's own quoter writes it.

 @param line - one line of the script

 @returns that line as the step file spells it

 @example
 ```ts
 asWrittenInTheStepFile({ line: "cd '~/x'" }); // "cd '\\''~/x'\\''"
 ```
 */
function asWrittenInTheStepFile({ line }: { readonly line: string; }): string {
  return shellQuote(line,)
    .slice(1, -1,);
}

/**
 The sentence one options reader refuses a line with.

 @param words - the words after the script's path

 @returns what the reader threw, as its own message

 @example
 ```ts
 const sentence = refusalOf({ words: ['gate', 'zb-r1'] });
 ```
 */
function refusalOf({ words }: { readonly words: readonly string[]; }): string {
  try {
    rentedGateOptionsOf({ argv: words, },);
  }
  catch (error) {
    if (error instanceof RentedMachineError)
      return error.message;
    throw error;
  }
  throw new Error(`the call ${words.join(' ',)} was not refused`);
}

/**
 Every call one stand-in recorded, one parsed entry per line.

 @param path - the record's own path

 @returns each call's verb and words, in the order the stand-in wrote them

 @example
 ```ts
 const calls = await recordedCalls({ path: standIn.callsPath });
 ```
 */
async function recordedCalls({ path }: { readonly path: string; }): Promise<readonly {
  readonly verb: string;
  readonly args: readonly string[];
}[]> {
  return (await standInCalls({ path, },)).map(function parsed(line: string,) {
    return JSON.parse(line,) as {
      readonly verb: string;
      readonly args: readonly string[];
    };
  },);
}

/**
 The folder a case's recipe stand-in lives in, and the file it records the words it was given in.
 */
type RecipeStandIn = {
  /**
   The folder a child finds the stand-in program in, which the case puts first on its `PATH`.
   */
  readonly folder: string;
  /**
   The file the stand-in records one JSON array of words per line in.
   */
  readonly callsPath: string;
};

/**
 The program a case writes as `node`, standing in for the ZFS guest recipe's own driver.

 It is a stand-in and nothing more, and no claim about what the real recipe prints rests on it. The recipe's `create`
 step rents a machine, so a control of the step a gate call reaches needs a program that records its own words and rents
 nothing: this one ends 1 for `create`, which stops the call at the step that makes the machine, and 0 for every other
 step, so a `destroy` case reads the call's own last line.
 */
const recipeStandInProgram = `
const fs = require('node:fs')
const words = process.argv.slice(2)
fs.appendFileSync(process.env.${RECIPE_STAND_IN_CALLS}, JSON.stringify(words) + String.fromCharCode(10))
process.exitCode = words.includes('create') ? 1 : 0
`;

/**
 Write the program a case's child finds as `node`, which stands in for the guest recipe's own driver.

 @param directory - the case's own scratch folder, which the stand-in's own folder sits in

 @returns the folder to put first on the child's `PATH` and the file its words are recorded in

 @example
 ```ts
 const recipe = await writeTheRecipeStandIn({ directory: scratch.path });
 ```
 */
async function writeTheRecipeStandIn({ directory }: { readonly directory: string; },): Promise<RecipeStandIn> {
  /**
   The folder the stand-in program is written in, which no other program of the child shares.
   */
  const folder = join(
    directory,
    'recipe-stand-in',
  );
  await writeStandInNodePrograms({
    folder,
    programs: { node: recipeStandInProgram },
  });
  return {
    folder,
    callsPath: join(
      directory,
      'recipe-stand-in-calls.jsonl',
    ),
  };
}

/**
 The environment a case gives its child with no backend named in it, which is the state issue 6894 was met in.

 The stand-in machines name a backend so a driver that reads the environment instead of its own words still has one
 (`bin/stand-in-mvm-that-runs-in-a-folder-for-tests.ts`), and a case about the flag alone takes that name away.

 @param environment - the fixture's own environment

 @returns that environment without the variable a guest driver reads a backend from

 @example
 ```ts
 const environment = environmentWithNoBackendNamed({ environment: machine.environment });
 ```
 */
function environmentWithNoBackendNamed({ environment, }: {
  readonly environment: Readonly<Record<string, string>>;
},): Readonly<Record<string, string>> {
  return Object.fromEntries(Object.entries(environment,)
    .filter(function isNoBackendName([name,],): boolean {
      return name !== GUEST_BACKEND_ENV_VAR;
    },),);
}

/**
 What one gate call of a case did: its own answer, and the two records its stand-ins wrote.
 */
type ABackendlessCall = {
  /**
   The status the gate's program exited with.
   */
  readonly status: number;
  /**
   What it wrote on standard output.
   */
  readonly stdout: string;
  /**
   What it wrote on standard error, where a refusal and the call's own lines both land.
   */
  readonly stderr: string;
  /**
   Every `mvm` call the machine's stand-in recorded, in the order the call made them.
   */
  readonly mvmCalls: readonly {
    readonly verb: string;
    readonly args: readonly string[];
  }[];
  /**
   Every recipe step the stand-in `node` recorded, one list of words per call.
   */
  readonly recipeCalls: readonly (readonly string[])[];
};

/**
 Run the gate's own program over one machine whose folder is a stand-in, with no backend named in the child's environment.

 @param words - the call's own words, which name the flag or do not

 @returns what the call answered and what the two stand-ins recorded

 @example
 ```ts
 const call = await aGateCallWithNoBackendNamed({ words: `--backend libvirt --prefix zb- gate zb-r1` });
 ```
 */
async function aGateCallWithNoBackendNamed({ words, }: { readonly words: string; },): Promise<ABackendlessCall> {
  await using scratch = await createGateScratchDirectory({ prefix: 'rented-gate-backend-', },);
  await using machine = await createMvmFolderMachineStandIn({
    machineName: CALL_NAME,
    sharedFolder: join(
      scratch.path,
      'machine-shared',
    ),
  },);
  /**
   The recipe stand-in this call's child finds as `node`.
   */
  const recipe = await writeTheRecipeStandIn({ directory: scratch.path, },);
  /**
   What the child that made the call wrote.
   */
  const run = await runAStandInDriver({
    program: gateCallDriverProgram,
    standIn: {
      directory: scratch.path,
      environment: {
        ...environmentWithNoBackendNamed({ environment: machine.environment, },),
        PATH: `${recipe.folder}:${machine.environment.PATH ?? ''}`,
        [RECIPE_STAND_IN_CALLS]: recipe.callsPath,
      },
    },
    variables: {
      RENTED_GATE_URL: gateModuleUrl(),
      CALL_WORDS: words,
    },
  },);
  return {
    status: run.status,
    stdout: run.stdout,
    stderr: run.stderr,
    mvmCalls: await recordedCalls({ path: machine.callsPath, },),
    recipeCalls: await recipeCallsOf({ path: recipe.callsPath, },),
  };
}

/**
 The word one recorded call gave the backend flag, or empty text when it gave none.

 @param words - one recorded call's own words

 @returns the word after the flag

 @example
 ```ts
 backendWordOf({ words: ['--backend', 'libvirt', 'list'] }); // 'libvirt'
 ```
 */
function backendWordOf({ words, }: { readonly words: readonly string[]; },): string {
  /**
   Where the flag stands, which is no place at all when the call named none.
   */
  const at = words.indexOf(BACKEND_FLAG,);
  return (at === (-1)) ? '' : (words[at + 1] ?? '');
}

await describe({
  name: '',
  children: [
    describe({
      name: 'a checks call on a machine that holds no tree',
      children: [
        it({
          name: 'lays the pushed tree down before the checks run, as a gate call does',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-gate-checks-unpack-', },);
            await using standIn = await createMvmStandIn({ answers: CHECKS_ANSWERS, },);
            /**
             What the child that made the call wrote.
             */
            const run = await runAStandInDriver({
              program: checksDriverProgram,
              standIn,
              variables: {
                RENTED_GATE_RUN_URL: gateRunModuleUrl(),
                CALL_NAME,
                LOG_DIR: scratch.path,
                CHECKS_DEADLINE_SECONDS: '900',
              },
            });
            expect(run.stderr,).toContain('status 0',);
            expect(run.status,).toBe(0,);
            /**
             The step file the machine would run, as the call pushed it.
             */
            const script = await pushedStepScriptOf({ logDirectory: scratch.path, },);
            /**
             The three lines a gate's own script lays a tree down with, which the checks' script runs too.
             */
            const unpackLines = [
              `rm --recursive --force ${RENTED_REPOSITORY_DIR}`,
              `mkdir --parents ${RENTED_REPOSITORY_DIR}`,
              'tar --extract --gzip --file ',
              GATE_SNAPSHOT_ARCHIVE,
            ];
            for (const line of unpackLines)
              expect(script,).toContain(line,);
            /**
             Where the tree is laid down, and where the script moves into it.
             */
            const unpackedAt = placeOf({
              script,
              line: 'tar --extract --gzip --file ',
            },);
            const cdAt = placeOf({
              script,
              line: asWrittenInTheStepFile({ line: `cd '${RENTED_REPOSITORY_DIR}'`, },),
            },);
            expect(unpackedAt,).toBeGreaterThan(-1,);
            expect(cdAt,).toBeGreaterThan(unpackedAt,);
            // The workspace's dependencies come from the tree just laid down, so the lockfile the call pushed is the one
            // the install reads.
            expect(placeOf({
              script,
              line: 'pnpm install --frozen-lockfile',
            },),).toBeGreaterThan(unpackedAt,);
          },
        },),
      ],
    },),
    describe({
      name: 'the prefix a gate call names its machines with',
      children: [
        it({
          name: 'reads the prefix out of the call\'s own words, and names the machine with it',
          fn: async () => {
            expect(rentedGateOptionsOf({ argv: [
              '--prefix',
              CALL_PREFIX,
              'gate',
              CALL_NAME,
            ], },),).toEqual({
              step: 'gate',
              name: CALL_NAME,
              checksDeadlineSeconds: DEFAULT_CHECKS_DEADLINE_SECONDS,
            },);
          },
        },),
        it({
          name: 'refuses a name outside the prefix the call gave, naming that prefix',
          fn: async () => {
            expect(refusalOf({ words: [
              '--prefix',
              CALL_PREFIX,
              'gate',
              'zc-r1',
            ], },),).toContain(`'zc-r1' does not begin with this round's prefix '${CALL_PREFIX}'`,);
          },
        },),
        it({
          name: 'refuses a call that gives no prefix, saying what to give',
          fn: async () => {
            expect(refusalOf({ words: ['gate', CALL_NAME,], },),).toContain('--prefix',);
          },
        },),
        it({
          name: 'reaches the provider\'s listing with the prefix the call gave, with no source file edited',
          fn: async () => {
            await using standIn = await createMvmStandIn({ answers: { list: [UNREADABLE_LISTING,], }, },);
            /**
             What the child that made the call wrote.
             */
            const run = await runAStandInDriver({
              program: gateCallDriverProgram,
              standIn,
              variables: {
                RENTED_GATE_URL: gateModuleUrl(),
                CALL_WORDS: `--prefix ${CALL_PREFIX} gate ${CALL_NAME}`,
              },
            });
            expect(run.status,).toBe(1,);
            // The listing is the first thing a gate call asks a provider, and the only thing this one reached. The
            // listing asks for the round's own prefix, because one round keeps one machine at a time and a create
            // refuses to stand beside a machine of the prefix.
            expect(run.stderr,).toContain(PROVIDER_500_LINE,);
            expect(await recordedCalls({ path: standIn.callsPath, },),).toEqual([{
              verb: 'list',
              args: ['--backend', 'ovh', 'list', '--prefix', CALL_PREFIX,],
            },],);
          },
        },),
        it({
          name: 'refuses a call that gives no prefix before any machine is asked about',
          fn: async () => {
            await using standIn = await createMvmStandIn({ answers: {}, },);
            /**
             What the child that made the call wrote.
             */
            const run = await runAStandInDriver({
              program: gateCallDriverProgram,
              standIn,
              variables: {
                RENTED_GATE_URL: gateModuleUrl(),
                CALL_WORDS: `gate ${CALL_NAME}`,
              },
            });
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('--prefix',);
            expect(await recordedCalls({ path: standIn.callsPath, },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'the image the gate machine is made from',
      children: [
        it({
          name: 'gives the guest recipe the catalogue image, which is a cloud image and not a template',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-gate-image-', },);
            await using standIn = await createMvmStandIn({ answers: { list: [{ status: 0, stdout: '', },], }, },);
            /**
             What the child that made the machine wrote.
             */
            const run = await runAStandInDriver({
              program: makingTheGateMachineProgram,
              standIn,
              variables: {
                RENTED_MACHINE_URL: rentedMachineModuleUrl(),
                RENTED_GATE_IMAGE_URL: gateMachineImageModuleUrl(),
                GUEST_BACKEND_URL: guestBackendModuleUrl(),
                CALL_NAME,
                LOG_DIR: scratch.path,
              },
            });
            expect(run.stderr,).toContain('made true',);
            expect(run.status,).toBe(0,);
            /**
             The words the recipe's `create` step was given, which the stand-in `node` recorded.
             */
            const [words] = await recipeCallsOf({ path: standIn.recipeCallsPath, },);
            expect(words,).toBeDefined();
            expect(words,).toContain('create',);
            expect(words,).toContain(CALL_NAME,);
            // The recipe reads the catalogue name from `--guest-image`, which is a cloud backend's image word; `--image`
            // names a custom template of this package's own, which a machine with no such template cannot boot.
            expect(words,).toContain('--guest-image',);
            expect(words?.[(words.indexOf('--guest-image',) + 1)],).toBe(RENTED_GATE_GUEST_IMAGE,);
            expect(words,).not.toContain('--image',);
          },
        },),
        it({
          name: 'names the image and the reason it was chosen in one line a person reads',
          fn: async () => {
            expect(gateMachineCreateWords({ backend: GUEST_BACKENDS.ovh, },),).toEqual([
              '--guest-image',
              RENTED_GATE_GUEST_IMAGE,
            ],);
            /**
             The line the call prints once the machine is made.
             */
            const line = gateMachineImageLineOf({
              backend: GUEST_BACKENDS.ovh,
              name: CALL_NAME,
            },);
            expect(line,).toContain(`'${CALL_NAME}'`,);
            expect(line,).toContain(RENTED_GATE_GUEST_IMAGE,);
            expect(line,).toContain('NS_GET_ID',);
            expect(line,).toContain('statmount(2)',);
          },
        }),
        it({
          name: 'reads the kernel release the machine answers and names it in the line a call prints',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-gate-kernel-', },);
            await using standIn = await createMvmStandIn({ answers: { exec: [{
              status: 0,
              stdout: `${STAND_IN_KERNEL_RELEASE}\n`,
            },], }, },);
            /**
             What the child that read the release wrote.
             */
            const run = await runAStandInDriver({
              program: readingTheKernelReleaseProgram,
              standIn,
              variables: {
                RENTED_GATE_IMAGE_URL: gateMachineImageModuleUrl(),
                CALL_NAME,
                LOG_DIR: scratch.path,
              },
            });
            expect(run.status,).toBe(0,);
            expect(run.stderr,).toContain(`boots kernel ${STAND_IN_KERNEL_RELEASE}`,);
            // The read is the machine's own `uname --kernel-release` through `mvm exec`, and not a number on this host.
            expect(await recordedCalls({ path: standIn.callsPath, },),).toEqual([{
              verb: 'exec',
              args: ['--backend', 'ovh', 'exec', CALL_NAME, '--', 'uname', '--kernel-release',],
            },],);
          },
        }),
        it({
          name: 'gives Beam the size words its work needs and no catalogue image or template',
          fn: async () => {
            expect(gateMachineCreateWords({ backend: GUEST_BACKENDS.beam, },),).toEqual([
              '--vcpus',
              String(RENTED_GATE_BEAM_VCPUS,),
              '--memory',
              String(RENTED_GATE_MEMORY_GIB,),
            ],);
            // Beam's account limits running vCPUs, so Beam alone gets the smaller count; libvirt keeps the full one.
            expect(RENTED_GATE_BEAM_VCPUS,).toBeLessThan(RENTED_GATE_VCPUS,);
            expect(gateMachineSizeWords({ backend: GUEST_BACKENDS.libvirt, },),).toEqual([
              '--vcpus',
              String(RENTED_GATE_VCPUS,),
              '--memory',
              String(RENTED_GATE_MEMORY_GIB,),
            ],);
            expect(gateMachineCreateWords({ backend: GUEST_BACKENDS.beam, },),).not.toContain('--guest-image',);
            expect(gateMachineCreateWords({ backend: GUEST_BACKENDS.beam, },),).not.toContain('--image',);
            /**
             The line a Beam gate call prints for the image it makes its machine from.
             */
            const line = gateMachineImageLineOf({
              backend: GUEST_BACKENDS.beam,
              name: CALL_NAME,
            },);
            expect(line,).toContain('Beam\'s own default Ubuntu 24.04 image',);
            expect(line,).toContain(CALL_NAME,);
          },
        }),
        it({
          name: 'refuses --flavor on Beam before any provider and says what to type',
          fn: async () => {
            /**
             What this call wrote.
             */
            const refused = await aGateCallWithNoBackendNamed({
              words: `${BACKEND_FLAG} beam --prefix ${CALL_PREFIX} --flavor ${RENTED_GATE_DEFAULT_OVH_FLAVOR} gate ${CALL_NAME}`,
            },);
            expect(refused.status,).toBe(1,);
            expect(refused.stderr,).toContain('--flavor names a size in a provider\'s catalogue',);
            expect(refused.stderr,).toContain('drop --flavor',);
            expect(refused.stderr,).toContain(
              `launcher exec -- mvm --backend beam sizes --vcpus ${String(RENTED_GATE_BEAM_VCPUS,)} --memory ${String(RENTED_GATE_MEMORY_GIB,)}`,
            );
            expect(refused.mvmCalls,).toEqual([],);
            expect(refused.recipeCalls,).toEqual([],);
            // The positive control: OVHcloud accepts the same word, so this refusal is about the backend and not the flag.
            expect(gateFlavorVerdict({
              backend: GUEST_BACKENDS.ovh,
              flavor: RENTED_GATE_DEFAULT_OVH_FLAVOR,
            },),).toEqual({ kind: 'allowed', },);
          },
        }),
        it({
          name: 'gives Google Cloud and the virtual provider four vCPUs and sixteen GiB, and names the Ubuntu 24.04 family',
          fn: async () => {
            for (const kind of ['gcloud', 'local-beam-gcloud',] as const) {
              const backend = GUEST_BACKENDS[kind];
              expect(gateMachineVcpusOf({ backend, },),).toBe(RENTED_GATE_GCLOUD_VCPUS,);
              expect(RENTED_GATE_GCLOUD_VCPUS,).toBe(RENTED_GATE_BEAM_VCPUS,);
              expect(RENTED_GATE_GCLOUD_VCPUS,).toBeLessThan(RENTED_GATE_VCPUS,);
              expect(gateMachineSizeWords({ backend, },),).toEqual([
                '--vcpus',
                String(RENTED_GATE_GCLOUD_VCPUS,),
                '--memory',
                String(RENTED_GATE_MEMORY_GIB,),
              ],);
              // Google Cloud's default is its image family, which `--image` does not take; the recipe passes no image word
              // and the line the call prints names the family the provider boots.
              expect(gateMachineCreateWords({ backend, },),).toEqual([
                '--vcpus',
                String(RENTED_GATE_GCLOUD_VCPUS,),
                '--memory',
                String(RENTED_GATE_MEMORY_GIB,),
              ],);
              expect(gateMachineCreateWords({ backend, },),).not.toContain('--guest-image',);
              expect(gateMachineCreateWords({ backend, },),).not.toContain('--image',);
              expect(gateMachineImageLineOf({ backend, name: CALL_NAME, },),).toContain(RENTED_GATE_GCLOUD_GUEST_IMAGE,);
              expect(gateMachineImageLineOf({ backend, name: CALL_NAME, },),).toContain(CALL_NAME,);
              const refusedFlavor = gateFlavorVerdict({ backend, flavor: RENTED_GATE_DEFAULT_OVH_FLAVOR, },);
              expect(refusedFlavor.kind,).toBe('refused',);
              if (refusedFlavor.kind === 'refused') {
                expect(refusedFlavor.problem,).toContain(
                  `launcher exec -- mvm --backend ${kind} sizes --vcpus ${String(RENTED_GATE_GCLOUD_VCPUS,)} --memory ${String(RENTED_GATE_MEMORY_GIB,)}`,
                );
              }
              expect(gateFlavorVerdict({ backend, },),).toEqual({ kind: 'allowed', },);
            }
          },
        },),
        it({
          name: 'refuses --flavor on Google Cloud and the virtual provider before any provider and says what to type',
          fn: async () => {
            /**
             The two backends that take four vCPUs and refuse `--flavor`.
             */
            const kinds = [
              'gcloud',
              'local-beam-gcloud',
            ] as const;
            /**
             What the two refused calls answered.
             */
            const refusedCalls = await Promise.all(kinds.map(function refusesOne(kind) {
              return aGateCallWithNoBackendNamed({
                words: `${BACKEND_FLAG} ${kind} --prefix ${CALL_PREFIX} --flavor ${RENTED_GATE_DEFAULT_OVH_FLAVOR} gate ${CALL_NAME}`,
              },);
            },),);
            for (const [index, kind,] of kinds.entries()) {
              const refused = refusedCalls[index];
              expect(refused,).toBeDefined();
              if (refused === undefined)
                continue;
              expect(refused.status,).toBe(1,);
              expect(refused.stderr,).toContain('--flavor names a size in a provider\'s catalogue',);
              expect(refused.stderr,).toContain('drop --flavor',);
              expect(refused.stderr,).toContain(
                `launcher exec -- mvm --backend ${kind} sizes --vcpus ${String(RENTED_GATE_GCLOUD_VCPUS,)} --memory ${String(RENTED_GATE_MEMORY_GIB,)}`,
              );
              expect(refused.mvmCalls,).toEqual([],);
              expect(refused.recipeCalls,).toEqual([],);
            }
          },
        },),
        it({
          name: 'gives Beam the size words on the recipe command line and never the OVHcloud image word',
          fn: async () => {
            /**
             What this call wrote.
             */
            const call = await aGateCallWithNoBackendNamed({
              words: `${BACKEND_FLAG} beam --prefix ${CALL_PREFIX} gate ${CALL_NAME}`,
            },);
            expect(call.status,).toBe(1,);
            expect(call.mvmCalls,).toEqual([{
              verb: 'list',
              args: [BACKEND_FLAG, 'beam', 'list', '--prefix', CALL_PREFIX,],
            },],);
            /**
             The words the recipe's `create` step was started with.
             */
            const [recipeWords] = call.recipeCalls;
            expect(recipeWords,).toBeDefined();
            expect(recipeWords,).toContain('create',);
            expect(backendWordOf({ words: recipeWords ?? [], },),).toBe('beam',);
            expect(recipeWords?.[(recipeWords.indexOf('--vcpus',) + 1)],).toBe(String(RENTED_GATE_BEAM_VCPUS,),);
            expect(recipeWords?.[(recipeWords.indexOf('--memory',) + 1)],).toBe(String(RENTED_GATE_MEMORY_GIB,),);
            expect(recipeWords,).not.toContain('--guest-image',);
            expect(recipeWords,).not.toContain(RENTED_GATE_GUEST_IMAGE,);
          },
        }),
        it({
          name: 'asks OVHcloud for the size its work needs when the call and environment name none, and honours either word',
          fn: async () => {
            expect(ovhFlavorInEffect({},),).toBe(RENTED_GATE_DEFAULT_OVH_FLAVOR,);
            expect(ovhFlavorInEffect({
              environmentFlavor: '',
            },),).toBe(RENTED_GATE_DEFAULT_OVH_FLAVOR,);
            expect(ovhFlavorInEffect({
              environmentFlavor: 'd2-8',
            },),).toBe('d2-8',);
            expect(ovhFlavorInEffect({
              environmentFlavor: 'd2-8',
              flavor: 'b3-16',
            },),).toBe('b3-16',);
          },
        }),
      ],
    },),

    //region The backend a gate call names

    describe({
      name: 'a whole-gate call with the flag and no variable in its environment',
      children: [
        it({
          name: 'reaches the step that makes the machine, with the flag on the listing and on the recipe command line',
          fn: async () => {
            const call = await aGateCallWithNoBackendNamed({
              words: `${BACKEND_FLAG} ${STAND_IN_BACKEND_WORD} --prefix ${CALL_PREFIX} ${CALL_NAME}`,
            },);
            // The step that makes the machine is reached, and it is reached before any provider is asked to create one:
            // the recipe stand-in is what answers, and it ends 1, which is where this call stops.
            expect(call.stderr,).toContain(MAKING_THE_MACHINE_LINE,);
            expect(call.status,).toBe(1,);
            // The listing the call read before it made anything now carries the flag the call was given, where the
            // environment named none, and asks for the round's own prefix, which is the machines this call may end.
            expect(call.mvmCalls,).toEqual([{
              verb: 'list',
              args: [BACKEND_FLAG, STAND_IN_BACKEND_WORD, 'list', '--prefix', CALL_PREFIX,],
            },],);
            // And the recipe's own command line names it too, because the recipe refuses a run that names no backend.
            const [recipeWords] = call.recipeCalls;
            expect(recipeWords,).toBeDefined();
            expect(recipeWords,).toContain('create',);
            expect(backendWordOf({ words: recipeWords ?? [], },),).toBe(STAND_IN_BACKEND_WORD,);
          },
        },),
        it({
          name: 'is refused with the sentence it has today when the backend is named in neither place',
          fn: async () => {
            const call = await aGateCallWithNoBackendNamed({ words: `--prefix ${CALL_PREFIX} ${CALL_NAME}`, },);
            expect(call.status,).toBe(1,);
            expect(call.stderr,).toContain(NO_BACKEND_SENTENCE,);
            // Nothing reaches a provider and no recipe step is started, which is what a backendless call has always done.
            expect(call.mvmCalls,).toEqual([],);
            expect(call.recipeCalls,).toEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: 'a checks call with the flag and no variable in its environment',
      children: [
        it({
          name: 'reaches the step that makes the machine, with the flag on the listing and on the recipe command line',
          fn: async () => {
            const call = await aGateCallWithNoBackendNamed({
              words: `${BACKEND_FLAG} ${STAND_IN_BACKEND_WORD} --prefix ${CALL_PREFIX} checks ${CALL_NAME}`,
            },);
            expect(call.stderr,).toContain(MAKING_THE_MACHINE_LINE,);
            expect(call.status,).toBe(1,);
            expect(call.mvmCalls,).toEqual([{
              verb: 'list',
              args: [BACKEND_FLAG, STAND_IN_BACKEND_WORD, 'list', '--prefix', CALL_PREFIX,],
            },],);
            const [recipeWords] = call.recipeCalls;
            expect(recipeWords,).toBeDefined();
            expect(recipeWords,).toContain('create',);
            expect(backendWordOf({ words: recipeWords ?? [], },),).toBe(STAND_IN_BACKEND_WORD,);
          },
        },),
        it({
          name: 'is refused with the sentence it has today when the backend is named in neither place',
          fn: async () => {
            const call = await aGateCallWithNoBackendNamed({
              words: `--prefix ${CALL_PREFIX} checks ${CALL_NAME}`,
            },);
            expect(call.status,).toBe(1,);
            expect(call.stderr,).toContain(NO_BACKEND_SENTENCE,);
            expect(call.mvmCalls,).toEqual([],);
            expect(call.recipeCalls,).toEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: 'a destroy call with the flag and no variable in its environment',
      children: [
        it({
          name: 'ends every machine of the round\'s prefix through the recipe, whose own command line hears the flag',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [
                  { status: 0, stdout: `${listingRowOf({ name: CALL_NAME, })}\n${listingRowOf({ name: ANOTHER_CALL_NAME, })}\n`, },
                  { status: 0, stdout: '', },
                ],
              },
            },);
            /**
             What the child that made the call wrote.
             */
            const run = await runAStandInDriver({
              program: gateCallDriverProgram,
              // The stand-in's own environment names a backend, which this group's cases take away so the flag is the
              // only place the call can hear one.
              standIn: {
                directory: standIn.directory,
                environment: environmentWithNoBackendNamed({ environment: standIn.environment, },),
              },
              variables: {
                RENTED_GATE_URL: gateModuleUrl(),
                CALL_WORDS: `${BACKEND_FLAG} ${STAND_IN_BACKEND_WORD} --prefix ${CALL_PREFIX} destroy ${CALL_NAME}`,
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stderr,).toContain(
              `nothing of the prefix '${CALL_PREFIX}' is left standing on the ${STAND_IN_BACKEND_WORD} backend: 2 ended, and the listing read again named none`,
            );
            /**
             The words the recipe's own destroy step was started with, one entry per machine of the prefix.
             */
            const recipeWords = await recipeCallsOf({ path: standIn.recipeCallsPath, },);
            expect(recipeWords,).toHaveLength(2,);
            expect(recipeWords[0],).toContain('destroy',);
            expect(recipeWords[0],).toContain(CALL_NAME,);
            expect(recipeWords[1],).toContain(ANOTHER_CALL_NAME,);
            expect(backendWordOf({ words: recipeWords[0] ?? [], },),).toBe(STAND_IN_BACKEND_WORD,);
            // The round's own question, asked with the prefix the call gave and read again after the destroys.
            expect(await recordedCalls({ path: standIn.callsPath, },),).toEqual([
              { verb: 'list', args: [BACKEND_FLAG, STAND_IN_BACKEND_WORD, 'list', '--prefix', CALL_PREFIX,], },
              { verb: 'list', args: [BACKEND_FLAG, STAND_IN_BACKEND_WORD, 'list', '--prefix', CALL_PREFIX,], },
            ],);
          },
        },),
        it({
          name: 'is refused with the sentence it has today when the backend is named in neither place',
          fn: async () => {
            const call = await aGateCallWithNoBackendNamed({
              words: `--prefix ${CALL_PREFIX} destroy ${CALL_NAME}`,
            },);
            expect(call.status,).toBe(1,);
            expect(call.stderr,).toContain(NO_BACKEND_SENTENCE,);
            // A machine that was never named a backend is never asked to go away either.
            expect(call.mvmCalls,).toEqual([],);
            expect(call.recipeCalls,).toEqual([],);
          },
        },),
        it({
          name: 'refuses a destroy whose prefix word bounds more than the round\'s two letters, reaching no provider',
          fn: async () => {
            // The word of four characters the gate used to accept: the destroy reads the round's prefix out of the
            // machine's own name and ends every machine of `zb-`, whatever longer word the caller typed, so a caller who
            // believed the longer word left another machine of the round billing.
            const refused = await aGateCallWithNoBackendNamed({
              words: `${BACKEND_FLAG} ${STAND_IN_BACKEND_WORD} --prefix ${A_LONGER_PREFIX_WORD} destroy ${CALL_NAME}`,
            },);
            expect(refused.status,).toBe(1,);
            expect(refused.stderr,).toContain(`'${A_LONGER_PREFIX_WORD}' is not two lowercase Latin letters`,);
            // Nothing reached a provider and no recipe step ran: neither a listing nor a destroy was asked for.
            expect(refused.mvmCalls,).toEqual([],);
            expect(refused.recipeCalls,).toEqual([],);
            // The positive control: the round's own two letters are accepted, so this case shows the check reading a
            // word and not refusing every word a caller gives.
            const accepted = await aGateCallWithNoBackendNamed({
              words: `${BACKEND_FLAG} ${STAND_IN_BACKEND_WORD} --prefix ${THE_ROUNDS_LETTERS} destroy ${CALL_NAME}`,
            },);
            expect(accepted.mvmCalls.length,).toBeGreaterThan(0,);
            expect(accepted.mvmCalls[0]?.verb,).toBe('list',);
          },
        },),
      ],
    },),

    //endregion The backend a gate call names
  ],
},);

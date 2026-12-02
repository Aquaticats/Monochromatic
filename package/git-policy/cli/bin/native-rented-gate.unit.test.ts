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

 No claim about the real provider rests on these controls. The line a failed listing answers with is copied from
 `doc/a-provider-500-on-a-rented-machines-push-is-reported-as-a-step-that-exited-1.md`, and every other answer is the
 stand-in's own shape.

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
  RENTED_REPOSITORY_DIR,
} from './native-rented-machine-command.ts';
import {
  RentedMachineError,
} from './native-rented-machine-error.ts';
import {
  gateMachineCreateWords,
  gateMachineImageLineOf,
  gateMachineKernelLineOf,
  RENTED_GATE_GUEST_IMAGE,
} from './native-rented-gate-machine-image.ts';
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
  createMvmStandIn,
  runAStandInDriver,
  standInCalls,
  standInRecord,
  type StandInAnswer,
} from './stand-in-mvm-for-tests.ts';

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
const { runTheChecks } = await import(process.env.RENTED_GATE_RUN_URL)
try {
  const status = await runTheChecks({
    chosen: { name: process.env.CALL_NAME, logDir: process.env.LOG_DIR },
    checksDeadlineSeconds: Number(process.env.CHECKS_DEADLINE_SECONDS),
  })
  process.stderr.write('status ' + String(status) + String.fromCharCode(10))
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;

/**
 The program a case runs to make one whole gate call, as `mise run //package/git-policy/cli:native:rented:gate` makes it.
 */
const gateCallDriverProgram = `
const { main } = await import(process.env.RENTED_GATE_URL)
try {
  process.exitCode = await main({ argv: process.env.CALL_WORDS.split(' ') })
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
const { makeTheMachineWhenNoneIsListed } = await import(process.env.RENTED_MACHINE_URL)
const { gateMachineCreateWords } = await import(process.env.RENTED_GATE_IMAGE_URL)
try {
  const made = await makeTheMachineWhenNoneIsListed({
    chosen: { name: process.env.CALL_NAME, logDir: process.env.LOG_DIR },
    createWords: gateMachineCreateWords(),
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
const { readTheMachinesKernelRelease, gateMachineKernelLineOf } = await import(process.env.RENTED_GATE_IMAGE_URL)
try {
  const release = await readTheMachinesKernelRelease({
    chosen: { name: process.env.CALL_NAME, logDir: process.env.LOG_DIR },
  })
  process.stderr.write(gateMachineKernelLineOf({ release }) + String.fromCharCode(10))
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;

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

 @returns the URL of the module holding `makeTheMachineWhenNoneIsListed`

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
 asWrittenInTheStepFile({ line: "cd '/home/ubuntu/x'" }); // "cd '\\''/home/ubuntu/x'\\''"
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
            // The listing is the first thing a gate call asks a provider, and the only thing this one reached.
            expect(run.stderr,).toContain(PROVIDER_500_LINE,);
            expect(await recordedCalls({ path: standIn.callsPath, },),).toEqual([{
              verb: 'list',
              args: ['--backend', 'ovh', 'list',],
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
            expect(gateMachineCreateWords(),).toEqual([
              '--guest-image',
              RENTED_GATE_GUEST_IMAGE,
            ],);
            /**
             The line the call prints once the machine is made.
             */
            const line = gateMachineImageLineOf({ name: CALL_NAME, },);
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
      ],
    },),
  ],
},);

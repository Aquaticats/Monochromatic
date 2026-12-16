import { spawnSync, } from 'node:child_process';
import {
  readFileSync,
  readdirSync,
} from 'node:fs';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GUEST_BACKENDS,
  GUEST_BACKEND_ENV_VAR,
  guestBackend,
  guestBackendWordOf,
  isGuestBackendKind,
  resolveGuestBackend,
} from './mvm-guest-backend.ts';

/**
 One backend's facts, as every guest step reads them.
 */
type ExpectedFacts = {
  readonly hostname: string;
  readonly rootWords: readonly string[];
  readonly sharedFolder: string;
  readonly pushDestination: string;
  readonly makesTheFolder: boolean;
};

/**
 The facts every guest step reads, as each backend answers them.
 A table rather than one expectation per claim, so a new backend is one row here.
 */
const EXPECTED_FACTS: Readonly<Record<string, ExpectedFacts>> = {
  beam: {
    hostname: 'mvm-guest-a',
    rootWords: [],
    sharedFolder: '/mnt/shared',
    pushDestination: '/mnt/shared/a.tar.gz',
    makesTheFolder: true,
  },
  libvirt: {
    hostname: 'guest-a',
    rootWords: [],
    sharedFolder: '/mnt/shared',
    pushDestination: '/shared/a.tar.gz',
    makesTheFolder: false,
  },
  ovh: {
    hostname: 'mvm-guest-a',
    rootWords: [
      'sudo',
      '--non-interactive',
      '--',
    ],
    sharedFolder: '/mnt/shared',
    pushDestination: '/mnt/shared/a.tar.gz',
    makesTheFolder: true,
  },
};

await describe({
  name: resolveGuestBackend.name,
  children: [
    it({
      name: 'refuses a run that names no backend, and says both ways of naming one',
      fn: async () => {
        /** What the refusal said, so the claim rests on the words a person reads. */
        let said = '';
        try {
          resolveGuestBackend({ env: {}, },);
        }
        catch (caught) {
          said = String(caught,);
        }
        expect(said,).toContain('no backend named',);
        expect(said,).toContain(GUEST_BACKEND_ENV_VAR,);
        expect(said,).toContain('--backend',);
        for (const kind of Object.keys(GUEST_BACKENDS,)) {
          expect(said,).toContain(kind,);
        }
      },
    },),
    it({
      name: `answers the environment's backend, ${GUEST_BACKEND_ENV_VAR}`,
      fn: async () => {
        const backend = resolveGuestBackend({ env: { [GUEST_BACKEND_ENV_VAR]: 'ovh', }, },);
        expect(backend.kind,).toBe('ovh',);
        expect(backend.mvmArgumentWords,).toEqual(['--backend', 'ovh',],);
      },
    },),
    it({
      name: 'lets the run\'s own word win over the environment',
      fn: async () => {
        const backend = resolveGuestBackend({
          raw: 'libvirt',
          env: { [GUEST_BACKEND_ENV_VAR]: 'ovh', },
        },);
        expect(backend.kind,).toBe('libvirt',);
      },
    },),
    it({
      name: 'falls through an empty word to the environment, as mvm does',
      fn: async () => {
        const backend = resolveGuestBackend({
          raw: '',
          env: { [GUEST_BACKEND_ENV_VAR]: 'ovh', },
        },);
        expect(backend.kind,).toBe('ovh',);
      },
    },),
    it({
      name: 'reads an empty variable as no word at all, and refuses it',
      fn: async () => {
        /** What the refusal said. */
        let said = '';
        try {
          resolveGuestBackend({ env: { [GUEST_BACKEND_ENV_VAR]: '', }, },);
        }
        catch (caught) {
          said = String(caught,);
        }
        expect(said,).toContain('no backend named',);
      },
    },),
    it({
      name: 'refuses a word no guest driver can drive, naming the word and the ones it can',
      fn: async () => {
        // `hetzner` is a backend `mvm` knows and this package's guest steps do not drive.
        for (const word of ['hetzner', 'kvm',]) {
          let said = '';
          try {
            resolveGuestBackend({ raw: word, env: {}, },);
          }
          catch (caught) {
            said = String(caught,);
          }
          expect(said,).toContain(`unknown backend '${word}'`,);
          for (const kind of Object.keys(GUEST_BACKENDS,)) {
            expect(said,).toContain(kind,);
          }
        }
      },
    },),
    it({
      name: 'reads the backend word a driver\'s own command line gives after its step',
      fn: async () => {
        expect(guestBackendWordOf({ argv: ['create', '--backend', 'ovh',], },),).toBe('ovh',);
        expect(guestBackendWordOf({ argv: ['create', '--name', 'guest-a',], },),).toBe('',);
      },
    },),
    it({
      name: 'reads this process\'s own backend from its environment',
      fn: async () => {
        /** The word this process started with, restored before the claim is read. */
        const saved = process.env[GUEST_BACKEND_ENV_VAR];
        process.env[GUEST_BACKEND_ENV_VAR] = 'ovh';
        /** What this process answers while the variable names ovh. */
        const answered = guestBackend().kind;
        if (saved === undefined) {
          Reflect.deleteProperty(process.env, GUEST_BACKEND_ENV_VAR,);
        }
        else {
          process.env[GUEST_BACKEND_ENV_VAR] = saved;
        }
        expect(answered,).toBe('ovh',);
      },
    },),
  ],
},);

await describe({
  name: isGuestBackendKind.name,
  children: [
    it({
      name: 'reads each kind a driver can drive',
      fn: async () => {
        for (const kind of Object.keys(GUEST_BACKENDS,)) {
          expect(isGuestBackendKind(kind,),).toBe(true,);
        }
      },
    },),
    it({
      name: 'reads a word that is no kind, or nearly one, as no kind',
      fn: async () => {
        expect(isGuestBackendKind('libvirt-2',),).toBe(false,);
        expect(isGuestBackendKind('ovh2',),).toBe(false,);
        expect(isGuestBackendKind('',),).toBe(false,);
      },
    },),
  ],
},);

/**
 One backend's case: the facts every guest step reads, as that backend answers them.

 @param kind - the backend's kind, which is how the case names itself

 @param expected - the facts that backend owes

 @returns the case

 @example
 ```ts
 aBackendCase('ovh', EXPECTED_FACTS.ovh);
 ```
 */
function aBackendCase(
  kind: string,
  expected: {
    readonly hostname: string;
    readonly rootWords: readonly string[];
    readonly sharedFolder: string;
    readonly pushDestination: string;
    readonly makesTheFolder: boolean;
  },
) {
  return it({
    name: `${kind} answers them`,
    fn: async () => {
      const backend = GUEST_BACKENDS[kind as keyof typeof GUEST_BACKENDS];
      expect(backend.mvmArgumentWords,).toEqual(['--backend', kind,],);
      expect(backend.hostnameOf('guest-a',),).toBe(expected.hostname,);
      expect(backend.rootWords,).toEqual(expected.rootWords,);
      expect(backend.guestSharedFolder,).toBe(expected.sharedFolder,);
      expect(backend.pushDestinationOf('a.tar.gz',),).toBe(expected.pushDestination,);
      expect(backend.makesTheSharedFolder !== undefined,).toBe(expected.makesTheFolder,);
    },
  },);
}

/**
 This package's `mise.toml`, read once, so a task's command line is what the claims below are about.
 */
const MISE_TOML: string = readFileSync(
  join(import.meta.dirname, '..', 'mise.toml',),
  'utf8',
);

/**
 The lines of this package's `mise.toml` that start a task's command, one command line each.
 */
const TASK_RUN_LINES: readonly string[] = MISE_TOML
  .split('\n',)
  .filter((line: string,): boolean => line.startsWith('run = ',),);

/**
 The program of a guest driver that a `mise.toml` command line starts, and the symbol saying a line starts none.

 A driver's word is what the line writes after `node e2e/`, read to the space or tab that ends it, so a task that named a
 backend beside the driver is still found and fails the claim below instead of dropping out of the reading.
 */
const NO_DRIVER: unique symbol = Symbol('command line of a task that starts no guest driver');

/**
 Characters that end a word of a command line, which are every character a line may write between two of its words.
 */
const wordEndingCharacters = ' \t\n\r\f\v';

/**
 What a search of one text inside another answers when the text is not there, as `String#indexOf` gives it.
 */
const NOT_FOUND = -1;

/**
 Whether a text holds a character that ends a word of a command line.

 @param text - the text one word of a command line was read from

 @returns whether any character of the text ends a word

 @example
 ```ts
 holdsAWordEnd('node e2e/x-guest.ts'); // false
 ```
 */
function holdsAWordEnd(text: string,): boolean {
  for (let index = 0; index < text.length; index += 1) {
    if (wordEndingCharacters.includes(text.charAt(index,),))
      return true;
  }
  return false;
}

/**
 The driver program one `mise.toml` command line starts, or {@link NO_DRIVER} for a line that starts none.

 A driver's word is the line's text from `node ` to the end of the driver's own name, and a word a space interrupts is
 no driver: a line that names two programs starts neither alone.

 @param line - one `run = "..."` line of this package's `mise.toml`

 @returns the `node e2e/<name>-guest.ts` word the line starts, or {@link NO_DRIVER}

 @example
 ```ts
 guestDriverOf('run = "node e2e/forced-act-guest.ts"'); // 'node e2e/forced-act-guest.ts'
 ```
 */
function guestDriverOf(line: string,): string | typeof NO_DRIVER {
  /**
   The word a task starts a guest driver's program with.
   */
  const programWord = 'node ';
  /**
   The folder of this package that holds every guest driver, as a task writes it after `node `.
   */
  const driverFolder = 'e2e/';
  /**
   What a driver program's name ends in, which is how every driver this package starts a guest with is named.
   */
  const driverSuffix = '-guest.ts';
  /**
   Where the program's own word starts, or {@link NOT_FOUND} for a line that starts no program this way.
   */
  const at = line.indexOf(programWord,);
  if (at === NOT_FOUND)
    return NO_DRIVER;
  /**
   Where the driver's own name ends, or {@link NOT_FOUND} for a program that is no guest driver.
   */
  const namedAt = line.indexOf(driverSuffix, at,);
  if (namedAt === NOT_FOUND)
    return NO_DRIVER;
  /**
   The path the word holds after `node `, which no space may interrupt and which lives in the drivers' own folder.
   */
  const path = line.slice(at + programWord.length, namedAt + driverSuffix.length,);
  if ((!path.startsWith(driverFolder,)) || holdsAWordEnd(path,))
    return NO_DRIVER;
  return line.slice(at, namedAt + driverSuffix.length,);
}

/**
 The tasks of this package's `mise.toml` whose program is a guest driver, one command line each, found whatever else the
 line says.

 A task's program ends in `-guest.ts`, which is how every driver this package starts a guest with is named, and the words
 before and after the driver are kept in what this reading finds, so a task that named a backend beside the driver is
 still found and fails the claim below instead of dropping out of the reading. A driver under another name is outside
 this reading, and so is a `run` written over several lines (`run = [`, `run = """`); the resolver's own refusal is what
 stops a run of the first, and the controls above hold what that refusal says.
 */
const GUEST_DRIVER_TASK_LINES: readonly string[] = TASK_RUN_LINES
  .filter((line: string,): boolean => guestDriverOf(line,) !== NO_DRIVER,);

/**
 The flag every backend names itself on, read from one backend's own argument words rather than written a second time.
 */
const BACKEND_FLAG: string = String(GUEST_BACKENDS.libvirt.mvmArgumentWords.at(0,),);

await describe({
  name: 'the tasks that start a guest driver',
  children: [
    it({
      name: 'every one of them is the driver alone, so the run names the backend and no task decides for it',
      fn: async () => {
        // A reading that found no task would pass every claim below.
        expect(GUEST_DRIVER_TASK_LINES.length,).toBeGreaterThan(0,);
        for (const line of GUEST_DRIVER_TASK_LINES) {
          /**
           The driver this task starts, which the line finds whatever else the task names beside it.
           */
          const driver = guestDriverOf(line,);
          expect(driver,).not.toBe(NO_DRIVER,);
          expect(line,).toBe(`run = "${String(driver,)}"`,);
        }
      },
    },),
    it({
      name: 'no task of this package names a backend or sets the backend variable in its command',
      fn: async () => {
        // A reading that found no command would pass every claim below, and the flag would then be unnamed.
        expect(TASK_RUN_LINES.length,).toBeGreaterThan(0,);
        expect(BACKEND_FLAG,).toBe(GUEST_BACKENDS.ovh.mvmArgumentWords.at(0,),);
        for (const line of TASK_RUN_LINES) {
          expect(line,).not.toContain(GUEST_BACKEND_ENV_VAR,);
          expect(line,).not.toContain(BACKEND_FLAG,);
        }
      },
    },),
  ],
},);

/**
 Every TypeScript file of this package's `e2e/` folder, one path and its text each, read once.

 A guest driver's own text is where the fault this reading was written against sits: a step that spells its backend at a
 call site of its own drives that one backend whatever the run named, while the module every step reads answers the
 backend the run chose. The reading covers the folder's whole tree, so a driver a split moves into a subfolder stays
 read, and it says in {@link GUEST_BACKEND_ENV_VAR} and the two quoted forms below what a driver must not spell.
 */
const E2E_FILES: readonly (readonly [string, string])[] = readdirSync(
  join(import.meta.dirname, '..', 'e2e',),
  {
    encoding: 'utf8',
    recursive: true,
  },
)
  .filter((entry: string,): boolean => entry.endsWith('.ts',),)
  .map(function readOne(entry: string,) {
    return [entry, readFileSync(join(import.meta.dirname, '..', 'e2e', entry,), 'utf8',),] as const;
  },);

await describe({
  name: 'the code under e2e/',
  children: [
    it({
      name: 'takes its backend from the one module and never spells one at a call site of its own',
      fn: async () => {
        // A reading that found no driver would pass every claim below, and so would one that never reached the file the
        // literal was found in.
        expect(E2E_FILES.length,).toBeGreaterThan(0,);
        expect(E2E_FILES.map(function pathOf(file: readonly [string, string],) {
          return file[0];
        },),).toContain('propagation-step-guest.ts',);
        /**
         The files that spell a backend where the one module should answer it, which this claim is about.
         */
        const filesSpellingABackend: readonly string[] = E2E_FILES
          .filter(function spellsOne(file: readonly [string, string],): boolean {
            const [, text,] = file;
            return text.includes('\'libvirt\'',)
              || text.includes('"libvirt"',)
              || text.includes(GUEST_BACKEND_ENV_VAR,);
          },)
          .map(function pathOf(file: readonly [string, string],): string {
            return file[0];
          },);
        expect(filesSpellingABackend,).toEqual([],);
      },
    },),
  ],
},);

await describe({
  name: 'the facts every guest step reads',
  children: Object.entries(EXPECTED_FACTS,)
    .map(function aKind(entry: readonly [string, (typeof EXPECTED_FACTS)[string]],) {
      return aBackendCase(entry[0], entry[1],);
    }),
},);

/**
 Every guest driver of this package, one script path under `e2e/` each, read from the folder rather than written down.

 A driver's program ends in `-guest.ts`, which is how every driver this package starts a guest with is named, so a driver
 added later is read the day it lands.
 */
const GUEST_DRIVER_PROGRAMS: readonly string[] = readdirSync(
  join(import.meta.dirname, '..', 'e2e',),
  {
    encoding: 'utf8',
    recursive: true,
  },
)
  .filter((entry: string,): boolean => entry.endsWith('-guest.ts',),)
  .toSorted();

/**
 The step word this control gives every driver, which no driver has.

 A word a driver knows would run a step, and this control runs none: nothing here reaches `mvm`, a guest or a machine.
 */
const NO_DRIVERS_STEP = 'no-such-step';

/**
 The variables a driver is started without, so the run names no backend and holds no credential of the cloud account.

 The backend variable is what the refusal is about. The rest are the cloud account's own names, which no step of this
 control reaches, and which a task's environment may carry into the command it starts.
 */
const VARIABLES_A_REFUSED_RUN_NAMES_NONE: readonly string[] = [
  GUEST_BACKEND_ENV_VAR,
  'OVH_ENDPOINT',
  'OVH_APPLICATION_KEY',
  'OVH_APPLICATION_SECRET',
  'OVH_CONSUMER_KEY',
  'MVM_OVH_PROJECT_ID',
];

/**
 The environment this process runs with, without the variables above.

 @returns the environment a driver of this control starts with

 @example
 ```ts
 spawnSync(process.execPath, ['e2e/forced-act-guest.ts', NO_DRIVERS_STEP], { env: environmentWithoutTheBackend() });
 ```
 */
function environmentWithoutTheBackend(): Readonly<NodeJS.ProcessEnv> {
  /**
   The names no driver of this control is given, as a set so each line of the environment is read once.
   */
  const refused = new Set(VARIABLES_A_REFUSED_RUN_NAMES_NONE,);
  return Object.fromEntries(
    Object.entries(process.env,)
      .filter(function namesNoRefusedVariable([name,],): boolean {
        return !refused.has(name,);
      },),
  );
}

await describe({
  name: 'a guest driver started with no backend named',
  children: [
    it({
      name: 'is a driver this reading found, so every case below is about a program that exists',
      fn: async () => {
        // A reading that found no driver would pass every case below.
        expect(GUEST_DRIVER_PROGRAMS.length,).toBeGreaterThan(0,);
        expect(GUEST_DRIVER_PROGRAMS,).toContain('forced-act-guest.ts',);
      },
    },),
    ...GUEST_DRIVER_PROGRAMS.map(function refusesOne(program: string,) {
      return it({
        name: `${program} refuses the run rather than the step`,
        fn: async () => {
          /**
           What the driver said, which this case reads: the refusal names both ways of naming a backend, so a run that
           names none learns how to name one instead of which steps the driver has.
           */
          const started = spawnSync(process.execPath, [join('e2e', program,), NO_DRIVERS_STEP,], {
            cwd: join(import.meta.dirname, '..',),
            encoding: 'utf8',
            env: environmentWithoutTheBackend(),
            stdio: ['ignore', 'pipe', 'pipe',],
          },);
          expect(started.status,).toBe(1,);
          expect(started.stderr,).toContain('no backend named',);
          expect(started.stderr,).not.toContain('unknown step',);
        },
      },);
    },),
  ],
},);

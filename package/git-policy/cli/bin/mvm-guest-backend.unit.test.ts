import { spawnSync, } from 'node:child_process';
import {
  readFileSync,
  readdirSync,
} from 'node:fs';
import {
  writeFile,
} from 'node:fs/promises';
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
  machineProviderNameOf,
  recordedProviderOf,
  resolveGuestBackend,
  virtualGuestHostnameOf,
} from './mvm-guest-backend.ts';
import {
  createGateScratchDirectory,
} from './stand-in-gate-programs-for-tests.ts';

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
  gcloud: {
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
  'local-beam-gcloud': {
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
 This package's committed Pants `BUILD` file, read once, so each target's arguments are what the claims below are about.
 */
const BUILD_TEXT: string = readFileSync(
  join(import.meta.dirname, '..', 'BUILD',),
  'utf8',
);

/**
 Every `args` line of this package's committed `BUILD`, one command line each.
 */
const TASK_ARG_LINES: readonly string[] = BUILD_TEXT
  .split('\n',)
  .filter((line: string,): boolean => line.trim().startsWith('args='),);

/**
 Whether one `args` line holds exactly one guest driver's path and no other word.

 @param line - one `args=` line of the package's committed `BUILD`

 @returns whether the line starts exactly one guest driver alone

 @example
 ```ts
 isGuestDriverArgLine('    args=["e2e/forced-act-guest.ts"],'); // true
 ```
 */
function isGuestDriverArgLine(line: string,): boolean {
  const trimmed = line.trim();
  const prefix = 'args=["e2e/';
  const suffix = '-guest.ts"],';
  if ((!trimmed.startsWith(prefix)) || (!trimmed.endsWith(suffix)))
    return false;
  const path = trimmed.slice(prefix.length, -suffix.length);
  return (path.length > 0) && (!path.includes('"')) && (!path.includes(','));
}

/**
 The args line of one target that starts a guest driver, or no line for a target that starts none.
 */
const GUEST_DRIVER_ARG_LINES: readonly string[] = TASK_ARG_LINES.filter(function startsGuestDriver(line: string,): boolean {
  return isGuestDriverArgLine(line,);
},);

/**
 The flag every backend names itself on, read from one backend's own argument words rather than written a second time.
 */
const BACKEND_FLAG: string = String(GUEST_BACKENDS.libvirt.mvmArgumentWords.at(0,),);

await describe({
  name: 'the targets that start a guest driver',
  children: [
    it({
      name: 'every one of them is the driver alone, so the run names the backend and no target decides for it',
      fn: async () => {
        // A reading that found no target would pass every claim below.
        expect(GUEST_DRIVER_ARG_LINES.length,).toBeGreaterThan(0,);
        for (const line of GUEST_DRIVER_ARG_LINES) {
          expect(isGuestDriverArgLine(line,),).toBe(true,);
          const trimmed = line.trim();
          const path = trimmed.slice('args=["'.length, -'"],'.length);
          expect(path.startsWith('e2e/'),).toBe(true,);
          expect(path.endsWith('-guest.ts'),).toBe(true,);
        }
      },
    },),
    it({
      name: 'no target of this package names a backend or sets the backend variable in its command',
      fn: async () => {
        // A reading that found no command would pass every claim below, and the flag would then be unnamed.
        expect(TASK_ARG_LINES.length,).toBeGreaterThan(0,);
        expect(BACKEND_FLAG,).toBe(GUEST_BACKENDS.ovh.mvmArgumentWords.at(0,),);
        for (const line of TASK_ARG_LINES) {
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
  name: 'the virtual provider record a guest hostname is read from',
  children: [
    it({
      name: 'names the concrete provider a readable record carries',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'guest-backend-record-', },);
        await writeFile(
          join(scratch.path, 'guest-a.json',),
          JSON.stringify({ version: 1, name: 'guest-a', provider: 'libvirt', state: 'ready', },),
        );
        expect(recordedProviderOf({ name: 'guest-a', recordsDirectory: scratch.path, },),).toBe('libvirt',);
        expect(virtualGuestHostnameOf({ name: 'guest-a', provider: recordedProviderOf({ name: 'guest-a', recordsDirectory: scratch.path, },), },),).toBe('guest-a',);
      },
    },),
    it({
      name: 'answers empty text when the record is missing, malformed or names no provider the virtual provider has',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'guest-backend-record-missing-', },);
        expect(recordedProviderOf({ name: 'guest-a', recordsDirectory: scratch.path, },),).toBe('',);
        await writeFile(join(scratch.path, 'guest-b.json',), 'not json',);
        expect(recordedProviderOf({ name: 'guest-b', recordsDirectory: scratch.path, },),).toBe('',);
        await writeFile(join(scratch.path, 'guest-c.json',), JSON.stringify({ provider: 'hetzner', },),);
        expect(recordedProviderOf({ name: 'guest-c', recordsDirectory: scratch.path, },),).toBe('',);
        expect(virtualGuestHostnameOf({ name: 'guest-b', provider: '', },),).toBe('mvm-guest-b',);
      },
    },),
    it({
      name: 'names the concrete provider for a concrete backend and the recorded provider for the virtual one when it is known',
      fn: async () => {
        expect(machineProviderNameOf({ backend: GUEST_BACKENDS.gcloud, name: 'zh-no-record-machine', },),).toBe('gcloud',);
        expect(machineProviderNameOf({ backend: GUEST_BACKENDS['local-beam-gcloud'], name: 'zh-no-record-machine', },),).toBe('local-beam-gcloud',);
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

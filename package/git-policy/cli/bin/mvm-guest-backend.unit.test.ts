import {
  readFileSync,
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
 The tasks of this package's `mise.toml` whose program is a guest driver, one command line each.

 A task's program ends in `-guest.ts`, which is how every driver this package starts a guest with is named. A driver
 under another name is outside this reading; the resolver's own refusal is what stops that one, and the controls above
 hold what that refusal says.
 */
const GUEST_DRIVER_TASK_LINES: readonly string[] = readFileSync(
  join(import.meta.dirname, '..', 'mise.toml',),
  'utf8',
)
  .split('\n',)
  .filter((line: string,): boolean => /^run = ".*node e2e\/\S*-guest\.ts"$/.test(line,),);

await describe({
  name: 'the tasks that start a guest driver',
  children: [
    it({
      name: 'every one of them names the backend its command runs with, so no task relies on a default',
      fn: async () => {
        // A reading that found no task would pass every claim below.
        expect(GUEST_DRIVER_TASK_LINES.length,).toBeGreaterThan(0,);
        for (const line of GUEST_DRIVER_TASK_LINES) {
          expect(line,).toMatch(/(?:MVM_BACKEND=[a-z]+|--backend [a-z]+)/,);
        }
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

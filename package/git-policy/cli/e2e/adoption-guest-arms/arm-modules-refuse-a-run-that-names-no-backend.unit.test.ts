/**
 Control: every arm module of this folder refuses a run that names no backend, before any step of it runs, with the
 sentence the resolver gives.

 An arm module resolves the backend where it loads, so a run that names none ends at that load: no step of any arm
 starts, and nothing here reaches `mvm`, a guest or a machine. This is the refusal the owner's answer of 2026-11-28 keeps
 (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
 "The guest recipe refuses to start when no backend is named"), and it stands beside the other half of the same bargain,
 which `holder-scan-arm-script-fixture.unit.test.ts` holds: a unit file beside a guest driver loads and passes with no
 backend named at all.

 The modules are read out of this folder rather than written down, and the reading is held to the five drivers below, so
 a new arm module that resolves at load and a driver that stops doing so both fail here instead of dropping out.
 */
import { spawnSync, } from 'node:child_process';
import {
  readdirSync,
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
  resolveGuestBackend,
} from '../../bin/mvm-guest-backend.ts';

//region What this control reads

/**
 The folder this control's modules live in.
 */
const THIS_FOLDER: string = import.meta.dirname;

/**
 The arm modules that resolve the backend as they load, which are this folder's five guest drivers.

 A module added beside them that resolves the backend at load is added here in the same commit, because the reading
 below is held to this list.
 */
const ARM_MODULES: readonly string[] = [
  'adoption-arm.ts',
  'holder-scan-arm.ts',
  'store-dataset-and-fsync.ts',
  'sweep-arm.ts',
  'unmount-arm.ts',
];

/**
 The statement a module's own top level resolves the backend with, followed by nothing else on its line.
 */
const LOAD_TIME_RESOLUTION = 'guestBackend();';

/**
 The words a binding of that resolution begins with.
 */
const BINDING_WORDS: readonly string[] = [
  'const ',
  'let ',
  'var ',
];

/**
 Whether one module resolves the backend as it loads.

 Only a statement that begins its own line is the module's top level: an indented call stands inside a function, so the
 shape a step resolves in is not a finding. The two shapes read here are the ones this folder writes, a bare call and a
 binding of one, and a third shape is a module that drops out of this reading until it is written down here, which the
 first case below fails on.

 @param text - the module's whole text

 @returns true when the module's top level calls the resolver

 @example
 ```ts
 resolvesAtLoad({ text: 'const backend = guestBackend();\n' }); // true
 resolvesAtLoad({ text: 'function f() {\n  const backend = guestBackend();\n}\n' }); // false
 ```
 */
function resolvesAtLoad({ text, }: { readonly text: string; },): boolean {
  return text
    .split('\n',)
    .some(function isALoadTimeResolution(line: string,): boolean {
      if (line === LOAD_TIME_RESOLUTION) return true;
      return BINDING_WORDS.some(function bindsIt(word: string,): boolean {
        return line.startsWith(word,) && line.endsWith(`= ${LOAD_TIME_RESOLUTION}`,);
      },);
    },);
}

/**
 Whether one entry of this folder is a module rather than this control.

 @param entry - one entry of the folder

 @returns true when the entry is a `.ts` file that is not a unit test file

 @example
 ```ts
 isAModule('sweep-arm.ts'); // true
 isAModule('sweep-arm.unit.test.ts'); // false
 ```
 */
function isAModule(entry: string,): boolean {
  if (!entry.endsWith('.ts',)) return false;
  return !entry.endsWith('.unit.test.ts',);
}

/**
 Every module of this folder, one name and its text each, read once.
 */
const MODULE_TEXTS: readonly (readonly [string, string])[] = readdirSync(
  THIS_FOLDER,
  { encoding: 'utf8', },
)
  .filter(isAModule,)
  .toSorted()
  .map(function readOne(entry: string,) {
    return [entry, readFileSync(join(THIS_FOLDER, entry,), 'utf8',),] as const;
  },);

/**
 The modules among those that resolve the backend as they load, in folder order.

 @returns the module names

 @example
 ```ts
 armModulesResolvingAtLoad(); // ['adoption-arm.ts', 'holder-scan-arm.ts', ...]
 ```
 */
function armModulesResolvingAtLoad(): readonly string[] {
  return MODULE_TEXTS
    .filter(function resolvesAtLoadHere(module: readonly [string, string],): boolean {
      return resolvesAtLoad({ text: module[1], },);
    },)
    .map(function nameOf(module: readonly [string, string],): string {
      return module[0];
    },);
}

//endregion What this control reads

//region The environment and the sentence

/**
 The variables a driver of this control is started without: the backend's own name, and the cloud account's, which no
 step here reaches and which a task's environment may carry into the command it starts.
 */
const VARIABLES_A_REFUSED_RUN_NAMES_NONE: ReadonlySet<string> = new Set([
  GUEST_BACKEND_ENV_VAR,
  'OVH_ENDPOINT',
  'OVH_APPLICATION_KEY',
  'OVH_APPLICATION_SECRET',
  'OVH_CONSUMER_KEY',
  'MVM_OVH_PROJECT_ID',
],);

/**
 The environment a module of this control starts in.

 @param backend - the backend word the run names, absent when the run names none

 @returns this process's environment with the variables above removed, and that word added when it is given

 @example
 ```ts
 environmentNaming({ backend: GUEST_BACKENDS.libvirt.kind });
 ```
 */
function environmentNaming({ backend, }: { readonly backend?: string; },): NodeJS.ProcessEnv {
  /**
   This process's environment, without the names a refused run must not carry.
   */
  const environment: NodeJS.ProcessEnv = Object.fromEntries(
    Object.entries(process.env,)
      .filter(function isKept(pair,): boolean {
        const [name, value,] = pair;
        if (value === undefined) return false;
        return !VARIABLES_A_REFUSED_RUN_NAMES_NONE.has(name,);
      },),
  );
  if (backend === undefined) return environment;
  return { ...environment, [GUEST_BACKEND_ENV_VAR]: backend, };
}

/**
 The words the refusal opens with, copied from the throw `resolveGuestBackend` makes in `bin/mvm-guest-backend.ts` rather
 than derived at run time: a control that read the sentence out of the resolver would follow whatever the resolver then
 said, so taking the refusal's own line out would leave it passing.
 */
const REFUSAL_OPENS_WITH = 'no backend named: a guest driver drives';

/**
 The sentence a run that names no backend is refused with, read from the resolver so this control also holds the whole
 of what a refused run is told, both ways of naming a backend included.

 @returns the message `resolveGuestBackend` throws when nothing names a backend

 @throws Error when the resolver answered such a run, or refused it with no message, which is a refusal this control
 cannot judge
 */
function refusalSentence(): string {
  try {
    resolveGuestBackend({ env: {}, },);
  }
  catch (caught) {
    if (!Error.isError(caught,)) throw caught;
    if (caught.message === '') {
      throw new Error('the resolver refused a run that names no backend with no message', { cause: caught, },);
    }
    return caught.message;
  }
  throw new Error('the resolver answered a run that names no backend',);
}

//endregion The environment and the sentence

await describe({
  name: '',
  children: [
    describe({
      name: 'the reading of this folder',
      children: [
        it({
          name: 'finds the five arm modules that resolve the backend as they load, and no other',
          fn: async () => {
            // A reading that found no module would pass every case below, and one that found the wrong set would run
            // the wrong drivers: a driver that stopped resolving at load drops out of this control without this line.
            expect(MODULE_TEXTS.length,).toBeGreaterThan(ARM_MODULES.length,);
            expect(armModulesResolvingAtLoad(),).toEqual(ARM_MODULES,);
          },
        },),
      ],
    },),
    describe({
      name: 'an arm module started with no backend named',
      children: ARM_MODULES.map(function refusesOne(program: string,) {
        return it({
          name: `${program} is refused before any step of it runs, with the sentence`,
          fn: async () => {
            /**
             The run, whose refusal is read from what the module said as it ended.
             */
            const started = spawnSync(process.execPath, [join(THIS_FOLDER, program,),], {
              encoding: 'utf8',
              env: environmentNaming({},),
              stdio: ['ignore', 'pipe', 'pipe',],
            },);
            // A step that had started would print, and every arm of this folder prints once it runs.
            expect(started.stdout,).toBe('',);
            expect(started.status,).toBe(1,);
            expect(started.stderr,).toContain(REFUSAL_OPENS_WITH,);
            expect(started.stderr,).toContain(refusalSentence(),);
          },
        },);
      },),
    },),
    describe({
      name: 'an arm module started with a backend named',
      children: ARM_MODULES.map(function loadsOne(program: string,) {
        return it({
          name: `${program} loads and runs no step, which is the arm the refusal is read against`,
          fn: async () => {
            /**
             The run a named backend carries past the load: a module of this folder is a step's body, and the driver
             that runs steps is another file, so loading one of these runs none.
             */
            const started = spawnSync(process.execPath, [join(THIS_FOLDER, program,),], {
              encoding: 'utf8',
              env: environmentNaming({ backend: GUEST_BACKENDS.libvirt.kind, },),
              stdio: ['ignore', 'pipe', 'pipe',],
            },);
            expect(started.stdout,).toBe('',);
            expect(started.stderr,).toBe('',);
            expect(started.status,).toBe(0,);
          },
        },);
      },),
    },),
  ],
},);

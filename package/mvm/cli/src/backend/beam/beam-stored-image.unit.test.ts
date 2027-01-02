/**
 Controls for the Beam stored dev-tools template through create, run, the
 virtual provider's Beam offer, expired sweeping, leftovers and remove-image.

 Every case runs the built `mvm` against `fixture.beam-cli-stand-in.ts` and a
 fake `systemd-run`; no real `beam` command runs and no machine exists anywhere.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import {
  BEAM_BAKE_UNIT,
  BEAM_DEVTOOLS_TEMPLATE_PREFIX,
  BEAM_PLAIN_IMAGE_NAME,
  beamBackend,
  beamDevToolsTemplateDescriptionOf,
  beamDevToolsTemplateNameOf,
  devToolsRecipeOf,
  isBeamDevToolsTemplateName,
  createAsksEachPlaceInTurnBackend,
  createProviderRecordStore,
  PRICE_LISTS_DIR_ENV,
  STORED_IMAGE_LIFETIME_MS,
  storedImageOfBeamTemplateRecord,
  storedImagesAt,
  type LocalContainerToolchainCheck,
  type LocalResourceProbe,
  type LocalToolchainCheck,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  installFakeSystemdRun,
  runCli,
  systemdRunCalls,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { copyGitRepository, } from '../../fixture.git-repository.ts';
import { CLAIM_DELAY_ENV, } from '../../fixture.fake-systemd-run.ts';
import {
  waitForSystemdRunCalls,
} from '../../fixture.wait-for-systemd-run-calls.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
  type WorldTemplate,
} from './fixture.beam-world.ts';
import {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
  fixtureGcloudPriceListRead,
} from '../price-lists/fixture.price-lists.ts';
import { it, } from '../../fixture.test-limits.ts';

//region Fixtures

/**
 Repository root holding the lock file the dev-tools recipe reads, found from
 wherever the test runner started the file.
 */
const REPOSITORY_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Recipe digest the planted templates carry: the one this checkout's Beam bake
 writes, which has no virtualization tools.
 */
const DIGEST = (await devToolsRecipeOf({ root: REPOSITORY_ROOT, },)).digest;

/**
 Digest of another recipe, made up.
 */
const OTHER_DIGEST = 'fedcba9876543210fedcba9876543210';

/**
 One hour in milliseconds.
 */
const HOUR_MS = 3_600_000;

/**
 One day in milliseconds.
 */
const DAY_MS = 24 * HOUR_MS;

/**
 A planted Beam dev-tools template made an age before a fixed time.

 @param ageMs - milliseconds before the fixed time the template was made

 @param nowMs - fixed current time in milliseconds since the Unix epoch

 @returns the template record the stand-in world holds

 @example
 ```ts
 const template = devToolsTemplateOfAge({ ageMs: HOUR_MS, nowMs: Date.now() });
 ```
 */
function devToolsTemplateOfAge({
  ageMs,
  digest = DIGEST,
  nowMs,
}: {
  readonly ageMs: number;
  readonly digest?: string;
  readonly nowMs: number;
},): {
  readonly name: string;
  readonly record: WorldTemplate;
} {
  /**
   Time the template was made.
   */
  const madeAtMs = nowMs - ageMs;
  /**
   Sealed name carrying the made-at time and digest prefix.
   */
  const name = beamDevToolsTemplateNameOf({
    digest,
    madeAtMs,
  },);
  return {
    name,
    record: {
      createdAtMs: madeAtMs,
      description: beamDevToolsTemplateDescriptionOf({
        digest,
        madeAtMs,
      },),
    },
  };
}

/**
 Runs one command of the built `mvm` on the Beam backend against the stand-in.

 @param args - words after the backend words

 @param env - variables naming the stand-in and its state

 @param sandbox - sandbox whose home and PATH the child gets

 @returns the exit status and both streams

 @example
 ```ts
 const result = await runBeamCli({ args: ['create', 'dev'], env, sandbox });
 ```
 */
async function runBeamCli({
  args,
  cwd,
  env,
  sandbox,
}: {
  readonly args: readonly string[];
  readonly cwd?: string;
  readonly env: Readonly<Record<string, string>>;
  readonly sandbox: Sandbox;
},) {
  await writeFile(
    join(sandbox.home, 'chromapm.lock.json',),
    await readFile(join(REPOSITORY_ROOT, 'chromapm.lock.json',), 'utf8',),
  );
  return await runCli({
    args,
    backendWords: [
      '--backend',
      'beam',
    ],
    ...((cwd === undefined) ? {} : { cwd, }),
    env: {
      MVM_DEV_TOOLS_LOCK_ROOT: REPOSITORY_ROOT,
      PATH: `${sandbox.bin}:/usr/bin:/bin`,
      ...env,
    },
    sandbox,
  },);
}

/**
 Installs the fake `systemd-run` with a short claim wait, so a create's detached
 start records itself with the fake's call log in `sandbox.state`.

 @param sandbox - sandbox receiving the executable

 @example
 ```ts
 await installQuickSystemdRun({ sandbox });
 ```
 */
async function installQuickSystemdRun({ sandbox, }: { readonly sandbox: Sandbox; },): Promise<void> {
  await installFakeSystemdRun({
    outcomes: ['accepted',],
    sandbox,
  },);
}

function withEnvironment({
  name,
  value,
}: {
  readonly name: string;
  readonly value?: string;
},): Disposable {
  /**
   Value the variable held before this scope.
   */
  const prior = process.env[name];
  if (value === undefined)
    Reflect.deleteProperty(process.env, name,);
  else
    process.env[name] = value;
  return {
    [Symbol.dispose](): void {
      if (prior === undefined)
        Reflect.deleteProperty(process.env, name,);
      else
        process.env[name] = prior;
    },
  };
}

/**
 Sets several environment variables for a `using` scope and restores them after.

 @param values - variables to set, with absent values removing the variable

 @returns disposable restoring every variable it set

 @example
 ```ts
 using _env = withEnvironments({ values: { MVM_BEAM_COMMAND: 'stand-in' } });
 ```
 */
function withEnvironments({ values, }: { readonly values: Readonly<Record<string, string>>; },): Disposable {
  /**
   Disposables restoring each variable.
   */
  const disposables = Object.entries(values,)
    .map(function setOne([name, value,],) {
      return withEnvironment({
        name,
        value,
      },);
    },);
  return {
    [Symbol.dispose](): void {
      for (const disposable of disposables.toReversed())
        disposable[Symbol.dispose]();
    },
  };
}

/**
 Whether a recorded Beam call starts the named `vm` subcommand words.

 @param call - one recorded argument vector

 @param words - subcommand words after `vm`

 @returns whether the vector has those words in order after `vm`
 */
function isBeamVmCommand({
  call,
  words,
}: {
  readonly call: readonly string[];
  readonly words: readonly string[];
},): boolean {
  /**
   Position of the `vm` subcommand word in this vector.
   */
  const at = call.indexOf('vm',);
  if (at === (-1))
    return false;
  return words.every(function matchesWord(word, index,) {
    return call[at + 1 + index] === word;
  },);
}

/**
 Finds a recorded Beam call whose subcommand words match a predicate.

 @param calls - recorded argument vectors

 @param match - predicate a vector must satisfy

 @returns the first matching vector, or an empty vector when none matched

 @example
 ```ts
 const createCall = findBeamCall({ calls, match: (call) => call[1] === 'new' });
 ```
 */
function findBeamCall({
  calls,
  match,
}: {
  readonly calls: readonly (readonly string[])[];
  readonly match: (call: readonly string[],) => boolean;
},): readonly string[] {
  return calls.find(match,) ?? [];
}

//endregion Fixtures

await describe({
  name: 'Beam stored dev-tools template through create and run',
  concurrency: 1,
  children: [
    it({
      name: 'boots the newest fresh stored template, names it with its age, and starts no bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        /**
         Fixed time the two planted templates are aged against.
         */
        const nowMs = Date.now();
        /**
         Older fresh template.
         */
        const older = devToolsTemplateOfAge({
          ageMs: 2 * HOUR_MS,
          nowMs,
        },);
        /**
         Newest fresh template.
         */
        const newest = devToolsTemplateOfAge({
          ageMs: HOUR_MS,
          nowMs,
        },);
        /**
         State directory holding both templates.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templates: {
              [older.name]: older.record,
              [newest.name]: newest.record,
            },
          },
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            'dev',
          ],
          env: {
            ...beamEnv({ state, }),
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain(`booting the stored Beam dev-tools template ${newest.name}`,);
        expect(result.stdout,).toContain('1 hour old',);
        /**
         Calls the stand-in recorded.
         */
        const calls = await beamCalls({ state, },);
        /**
         The `vm new` call this create made.
         */
        const createCall = findBeamCall({
          calls,
          match: function isCreate(call,) {
            return isBeamVmCommand({ call, words: ['new'], },);
          },
        },);
        expect(createCall,).toContain('--template',);
        expect(createCall,).toContain(newest.name,);
        expect(createCall,).not.toContain('--image',);
        expect((await readBeamWorld({ state, },)).machines['mvm-dev']?.template,).toBe(newest.name,);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'takes the template of this recipe before a newer one of another recipe and starts no bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        const nowMs = Date.now();
        const other = devToolsTemplateOfAge({
          ageMs: HOUR_MS,
          digest: OTHER_DIGEST,
          nowMs,
        },);
        const current = devToolsTemplateOfAge({
          ageMs: 2 * HOUR_MS,
          nowMs,
        },);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templates: {
              [other.name]: other.record,
              [current.name]: current.record,
            },
          },
        },);
        const result = await runBeamCli({
          args: ['create', 'dev',],
          env: {
            ...beamEnv({ state, }),
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain(`booting the stored Beam dev-tools template ${current.name}`,);
        expect(result.stdout,).not.toContain(`booting the stored Beam dev-tools template ${other.name}`,);
        const createCall = findBeamCall({
          calls: await beamCalls({ state, },),
          match: function isCreate(call,) {
            return isBeamVmCommand({ call, words: ['new'], },);
          },
        },);
        expect(createCall,).toContain('--template',);
        expect(createCall,).toContain(current.name,);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'boots a template of another recipe, says why, starts a bake, and removes no fresh template of another recipe',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        const other = devToolsTemplateOfAge({
          ageMs: HOUR_MS,
          digest: OTHER_DIGEST,
          nowMs: Date.now(),
        },);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templates: {
              [other.name]: other.record,
            },
          },
        },);
        const result = await runBeamCli({
          args: ['create', 'dev',],
          env: {
            ...beamEnv({ state, }),
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain(`booting the stored Beam dev-tools template ${other.name}`,);
        expect(result.stdout,).toContain('made from another recipe',);
        expect(result.stdout,).toContain('starts a dev-tools template bake beside itself',);
        const createCall = findBeamCall({
          calls: await beamCalls({ state, },),
          match: function isCreate(call,) {
            return isBeamVmCommand({ call, words: ['new'], },);
          },
        },);
        expect(createCall,).toContain('--template',);
        expect(createCall,).toContain(other.name,);
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: BEAM_BAKE_UNIT,
        },),).toContain('bake-stored-image',);
        expect(Object.keys((await readBeamWorld({ state, },)).templates ?? {},),).toEqual([other.name,],);
      },
    },),
    it({
      name: 'boots the plain image with one line and starts a detached bake when no template is stored',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        /**
         State directory holding no template.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            'dev',
          ],
          env: {
            ...beamEnv({ state, }),
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('no dev-tools template is stored',);
        expect(result.stdout,).toContain('starts a dev-tools template bake beside itself',);
        expect(result.stdout,).toContain(`started a dev-tools template bake in the background unit ${BEAM_BAKE_UNIT}.service`,);
        /**
         The `vm new` call this create made.
         */
        const createCall = findBeamCall({
          calls: await beamCalls({ state, },),
          match: function isCreate(call,) {
            return isBeamVmCommand({ call, words: ['new'], },);
          },
        },);
        expect(createCall,).not.toContain('--template',);
        expect(createCall,).not.toContain('--image',);
        /**
         Arguments of the detached bake-unit start.
         */
        const unitArgs = await waitForSystemdRunCalls({
          sandbox,
          unitName: BEAM_BAKE_UNIT,
        },);
        expect(unitArgs,).toContain(`--unit=${BEAM_BAKE_UNIT}`,);
        expect(unitArgs,).toContain('--user',);
        expect(unitArgs,).toContain('--collect',);
        expect(unitArgs,).toContain('--expand-environment=no',);
        expect(unitArgs,).toContain('bake-stored-image',);
        expect(unitArgs.some(function namesRoot(argument,) {
          return argument.startsWith('--setenv=MVM_BEAM_BAKE_ROOT=',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'removes an expired dev-tools template met while listing, leaves a worktree template, and bakes',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        /**
         Time the expired template is aged against.
         */
        const nowMs = Date.now();
        /**
         Dev-tools template older than one day.
         */
        const expired = devToolsTemplateOfAge({
          ageMs: STORED_IMAGE_LIFETIME_MS + DAY_MS,
          nowMs,
        },);
        /**
         Worktree run-commit template that must stay.
         */
        const worktreeName = 'wt-0123456789ab';
        /**
         State directory holding both templates.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templates: {
              [expired.name]: expired.record,
              [worktreeName]: {
                createdAtMs: nowMs - (3 * DAY_MS),
              },
            },
          },
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            'dev',
          ],
          env: {
            ...beamEnv({ state, }),
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain(`removed the expired dev-tools template ${expired.name}`,);
        expect(result.stdout,).toContain('every stored dev-tools template is 24 hours old or older',);
        /**
         Templates the stand-in world still holds.
         */
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.templates ?? {},),).toEqual([worktreeName,],);
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: BEAM_BAKE_UNIT,
        },),).toContain('bake-stored-image',);
      },
    },),
    it({
      name: 'treats a template made exactly one lifetime before now as expired',
      fn: async () => {
        /**
         Fixed time the boundary is judged at.
         */
        const nowMs = 1_766_500_000_000;
        /**
         Template record made at that exact boundary.
         */
        const record = {
          name: beamDevToolsTemplateNameOf({
            digest: DIGEST,
            madeAtMs: nowMs - STORED_IMAGE_LIFETIME_MS,
          },),
          description: beamDevToolsTemplateDescriptionOf({
            digest: DIGEST,
            madeAtMs: nowMs - STORED_IMAGE_LIFETIME_MS,
          },),
          createdAtMs: nowMs - STORED_IMAGE_LIFETIME_MS,
        };
        /**
         Lifetime split at the exact boundary.
         */
        const split = storedImagesAt({
          images: [storedImageOfBeamTemplateRecord(record,),],
          nowMs,
        },);
        expect(split.fresh,).toEqual([],);
        expect(split.expired,).toHaveLength(1,);
      },
    },),
    it({
      name: 'falls back to the plain image with a line saying why when the template listing cannot be read',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        /**
         State directory whose template listing fails.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templateListFails: 'PERMISSION_DENIED for template list',
          },
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            'dev',
          ],
          env: {
            ...beamEnv({ state, }),
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('the Beam template listing could not be read',);
        expect(result.stdout,).toContain('PERMISSION_DENIED',);
        expect(result.stdout,).toContain("boots Beam's plain Ubuntu image",);
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: BEAM_BAKE_UNIT,
        },),).toContain('bake-stored-image',);
      },
    },),
    it({
      name: 'retries on the plain image and starts a bake when the stored template is refused',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        /**
         Fresh stored template the create will have refused.
         */
        const fresh = devToolsTemplateOfAge({
          ageMs: HOUR_MS,
          nowMs: Date.now(),
        },);
        /**
         State directory refusing that template once.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            refuseTemplates: [fresh.name,],
            templates: {
              [fresh.name]: fresh.record,
            },
          },
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            'dev',
          ],
          env: {
            ...beamEnv({ state, }),
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain(`the stored Beam dev-tools template ${fresh.name} was refused`,);
        expect(result.stdout,).toContain("booting Beam's plain Ubuntu image instead",);
        /**
         The two `vm new` calls this create made.
         */
        const creates = (await beamCalls({ state, },)).filter(function isCreate(call,) {
          return isBeamVmCommand({ call, words: ['new'], },);
        },);
        expect(creates,).toHaveLength(2,);
        expect(creates[0],).toContain('--template',);
        expect(creates[1],).not.toContain('--template',);
        expect((await readBeamWorld({ state, },)).machines['mvm-dev'],).toBeDefined();
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: BEAM_BAKE_UNIT,
        },),).toContain('bake-stored-image',);
      },
    },),
    it({
      name: 'boots the plain image with no listing read and no bake for --image ubuntu-plain',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        /**
         Fresh template a default create would use.
         */
        const fresh = devToolsTemplateOfAge({
          ageMs: HOUR_MS,
          nowMs: Date.now(),
        },);
        /**
         State directory holding the fresh template.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templates: {
              [fresh.name]: fresh.record,
            },
          },
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            'dev',
            '--image',
            BEAM_PLAIN_IMAGE_NAME,
          ],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         Every call the stand-in recorded.
         */
        const calls = await beamCalls({ state, },);
        expect(calls.some(function isTemplateList(call,) {
          return isBeamVmCommand({ call, words: ['template', 'list'], },);
        },),).toBe(false,);
        /**
         The `vm new` call.
         */
        const createCall = findBeamCall({
          calls,
          match: function isCreate(call,) {
            return isBeamVmCommand({ call, words: ['new'], },);
          },
        },);
        expect(createCall,).not.toContain('--template',);
        expect(createCall,).not.toContain('--image',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'boots a named image with no listing read and no bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        /**
         Fresh template a default create would use.
         */
        const fresh = devToolsTemplateOfAge({
          ageMs: HOUR_MS,
          nowMs: Date.now(),
        },);
        /**
         State directory holding the fresh template.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templates: {
              [fresh.name]: fresh.record,
            },
          },
        },);
        /**
         Named registry image other than the plain name.
         */
        const namedImage = 'docker.io/library/ubuntu:24.04';
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            'dev',
            '--image',
            namedImage,
          ],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         Every call the stand-in recorded.
         */
        const calls = await beamCalls({ state, },);
        expect(calls.some(function isTemplateList(call,) {
          return isBeamVmCommand({ call, words: ['template', 'list'], },);
        },),).toBe(false,);
        /**
         The `vm new` call.
         */
        const createCall = findBeamCall({
          calls,
          match: function isCreate(call,) {
            return isBeamVmCommand({ call, words: ['new'], },);
          },
        },);
        expect(createCall,).toContain('--image',);
        expect(createCall,).toContain(namedImage,);
        expect(createCall,).not.toContain('--template',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'run-commit takes the template of this recipe before a newer one of another recipe and starts no bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
        const nowMs = Date.now();
        const other = devToolsTemplateOfAge({
          ageMs: HOUR_MS,
          digest: OTHER_DIGEST,
          nowMs,
        },);
        const current = devToolsTemplateOfAge({
          ageMs: 2 * HOUR_MS,
          nowMs,
        },);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            execReply: {
              exit_code: 0,
              stderr: '',
              stdout: 'run-commit-through-template\n',
            },
            templates: {
              [other.name]: other.record,
              [current.name]: current.record,
            },
          },
        },);
        const result = await runBeamCli({
          args: ['run-commit', '--', 'echo hi',],
          cwd: fixture.work,
          env: {
            ...beamEnv({ state, }),
            GIT_CONFIG_GLOBAL: '/dev/null',
            GIT_CONFIG_NOSYSTEM: '1',
            MVM_BEAM_COMMAND_START_WAIT_MS: '400',
            PATH: `${sandbox.bin}:/usr/bin:${process.env.PATH ?? ''}`,
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('run-commit-through-template',);
        expect(result.stderr,).toContain(`booting the stored Beam dev-tools template ${current.name}`,);
        expect(result.stderr,).not.toContain(`booting the stored Beam dev-tools template ${other.name}`,);
        const createCall = findBeamCall({
          calls: await beamCalls({ state, },),
          match: function isCreate(call,) {
            return isBeamVmCommand({ call, words: ['new'], },);
          },
        },);
        expect(createCall,).toContain('--template',);
        expect(createCall,).toContain(current.name,);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'run-commit boots a template of another recipe, says why and starts one bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
        const other = devToolsTemplateOfAge({
          ageMs: HOUR_MS,
          digest: OTHER_DIGEST,
          nowMs: Date.now(),
        },);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            execReply: {
              exit_code: 0,
              stderr: '',
              stdout: 'run-commit-through-other\n',
            },
            templates: {
              [other.name]: other.record,
            },
          },
        },);
        const result = await runBeamCli({
          args: ['run-commit', '--', 'echo hi',],
          cwd: fixture.work,
          env: {
            ...beamEnv({ state, }),
            [CLAIM_DELAY_ENV]: '10',
            GIT_CONFIG_GLOBAL: '/dev/null',
            GIT_CONFIG_NOSYSTEM: '1',
            MVM_BEAM_COMMAND_START_WAIT_MS: '400',
            PATH: `${sandbox.bin}:/usr/bin:${process.env.PATH ?? ''}`,
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('run-commit-through-other',);
        expect(result.stderr,).toContain(`booting the stored Beam dev-tools template ${other.name}`,);
        expect(result.stderr,).toContain('made from another recipe',);
        expect(result.stderr,).toContain('starts a dev-tools template bake beside itself',);
        const createCall = findBeamCall({
          calls: await beamCalls({ state, },),
          match: function isCreate(call,) {
            return isBeamVmCommand({ call, words: ['new'], },);
          },
        },);
        expect(createCall,).toContain('--template',);
        expect(createCall,).toContain(other.name,);
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: BEAM_BAKE_UNIT,
        },),).toContain('bake-stored-image',);
      },
    },),
    it({
      name: 'uses the newest fresh stored template for an ephemeral run',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        /**
         Fresh template a run should boot.
         */
        const fresh = devToolsTemplateOfAge({
          ageMs: HOUR_MS,
          nowMs: Date.now(),
        },);
        /**
         State directory holding the fresh template.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            execReply: {
              exit_code: 0,
              stderr: '',
              stdout: 'run-through-template\n',
            },
            templates: {
              [fresh.name]: fresh.record,
            },
          },
        },);
        /**
         What this run printed.
         */
        const result = await runBeamCli({
          args: [
            'run',
            '--',
            'echo hi',
          ],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('run-through-template',);
        /**
         The `vm new` call.
         */
        const createCall = findBeamCall({
          calls: await beamCalls({ state, },),
          match: function isCreate(call,) {
            return isBeamVmCommand({ call, words: ['new'], },);
          },
        },);
        expect(createCall,).toContain('--template',);
        expect(createCall,).toContain(fresh.name,);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'uses the newest fresh stored template when the virtual provider makes a Beam offer',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        /**
         Fresh template the virtual provider's Beam offer should boot.
         */
        const fresh = devToolsTemplateOfAge({
          ageMs: HOUR_MS,
          nowMs: Date.now(),
        },);
        /**
         State directory holding it.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templates: {
              [fresh.name]: fresh.record,
            },
          },
        },);
        /**
         Dummy provider answering no machine listing; no other operation runs.
         */
        function dummyBackend() {
          return {
            clone: async function clone() {},
            create: async function create() {
              throw new Error('not offered',);
            },
            destroy: async function destroy() {},
            destroyAll: async function destroyAll() {},
            exec: async function exec() {
              return {
                exitCode: 0,
                stderr: '',
                stdout: '',
              };
            },
            leftovers: async function leftovers() {
              return [];
            },
            list: async function list() {
              return [];
            },
            pullFile: async function pullFile() {
              return Buffer.alloc(0,);
            },
            pushFile: async function pushFile() {
              return '';
            },
            run: async function run() {
              throw new Error('not offered',);
            },
            shell: async function shell() {},
            sizes: async function sizes() {
              throw new Error('not offered',);
            },
            update: async function update() {},
          };
        }
        /**
         Resource probe over the LXO threshold so local is skipped.
         */
        const probe: LocalResourceProbe = {
          atOrAboveThreshold: true,
          readings: [],
        };
        /**
         Toolchain check saying this machine cannot run a local guest.
         */
        const toolchain: LocalToolchainCheck = {
          kvm: false,
          platform: 'linux',
          qemuImg: true,
          reason: 'not usable in this case',
          usable: false,
          virsh: true,
        };
        /**
         Container toolchain check with no Podman.
         */
        const containerToolchain: LocalContainerToolchainCheck = {
          platform: 'linux',
          podman: false,
          reason: 'no Podman in this case',
          usable: false,
        };
        /**
         Record folder for this virtual provider.
         */
        const dir = await mkdtemp(join(
          scratchRoot(),
          'mvm-beam-template-virtual-',
        ),);
        /**
         Virtual provider assembled over the real Beam backend and stand-ins.
         */
        const backend = createAsksEachPlaceInTurnBackend({
          containerToolchain: async function containerAnswer() {
            return containerToolchain;
          },
          listCloudRunOffers: async function noRunOffers() {
            return [];
          },
          listGcloudOffers: async function noGcloudOffers() {
            return [];
          },
          newAttemptId: function attempt() {
            return 'attempt-1';
          },
          notifyOwner: async function noNotice() {
            return {
              failure: '',
              sent: true,
            };
          },
          probeResources: async function probeAnswer() {
            return probe;
          },
          providers: {
            aws: dummyBackend(),
            beam: beamBackend,
            'beam-container': dummyBackend(),
            gcloud: dummyBackend(),
            'gcloud-run': dummyBackend(),
            libvirt: dummyBackend(),
            podman: dummyBackend(),
          },
          readBeamPriceList: async function beamPrices() {
            return fixtureBeamPriceListRead();
          },
          readCloudRunPriceList: async function cloudRunPrices() {
            return fixtureCloudRunPriceListRead();
          },
          readGcloudPriceList: async function gcloudPrices() {
            return fixtureGcloudPriceListRead();
          },
          records: createProviderRecordStore({ dir, },),
          spotProviderVerdicts: () => Promise.resolve(new Map(),),
          toolchain: async function toolchainAnswer() {
            return toolchain;
          },
        },);
        /**
         Environment variables the real Beam backend reads in this process.
         */
        const beamValues = {
          ...beamEnv({ state, },),
          [PRICE_LISTS_DIR_ENV]: join(sandbox.home, '.cache', 'mvm', 'price-lists'),
        };
        using _env = withEnvironments({ values: beamValues, },);
        await using _cleanup = {
          async [Symbol.asyncDispose](): Promise<void> {
            await rm(dir, { force: true, recursive: true, });
          },
        };
        /**
         What the virtual provider's create answered.
         */
        const made = await backend.create({
          name: 'dev',
          needs: ['own-kernel',],
        },);
        expect(made.provider,).toBe('beam',);
        /**
         The `vm new` call.
         */
        const createCall = findBeamCall({
          calls: await beamCalls({ state, },),
          match: function isCreate(call,) {
            return isBeamVmCommand({ call, words: ['new'], },);
          },
        },);
        expect(createCall,).toContain('--template',);
        expect(createCall,).toContain(fresh.name,);
      },
    },),
    it({
      name: 'leftovers names fresh dev-tools and worktree templates with their ages, and update removes expired ones',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installQuickSystemdRun({ sandbox, },);
        /**
         Time the planted templates are aged against.
         */
        const nowMs = Date.now();
        /**
         Fresh dev-tools template.
         */
        const fresh = devToolsTemplateOfAge({
          ageMs: 2 * HOUR_MS,
          nowMs,
        },);
        /**
         Worktree run-commit template made an hour ago.
         */
        const worktreeName = 'wt-0123456789ab';
        /**
         Expired dev-tools template the listings must leave for a create or
         update to remove.
         */
        const expired = devToolsTemplateOfAge({
          ageMs: STORED_IMAGE_LIFETIME_MS + HOUR_MS,
          nowMs,
        },);
        /**
         State directory holding all three.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templates: {
              [fresh.name]: fresh.record,
              [expired.name]: expired.record,
              [worktreeName]: {
                createdAtMs: nowMs - HOUR_MS,
              },
            },
          },
        },);
        /**
         Leftovers listing.
         */
        const listed = await runBeamCli({
          args: ['leftovers',],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        expect(listed.stdout,).toContain(`stored dev-tools template ${fresh.name}`,);
        expect(listed.stdout,).toContain('2 hours old',);
        expect(listed.stdout,).toContain(`mvm --backend beam remove-image ${fresh.name}`,);
        expect(listed.stdout,).toContain(`stored dev-tools template ${expired.name}`,);
        expect(listed.stdout,).toContain('expired: the next create or `mvm update` removes it',);
        expect(listed.stdout,).toContain(`run-commit template ${worktreeName}`,);
        expect(listed.stdout,).toContain('1 hour old',);
        expect(listed.stdout,).toContain(`mvm --backend beam remove-template ${worktreeName}`,);
        /**
         Templates left after leftovers, which removes nothing.
         */
        const afterLeftovers = await readBeamWorld({ state, },);
        expect(Object.keys(afterLeftovers.templates ?? {},).toSorted(),).toEqual([fresh.name, expired.name, worktreeName,].toSorted(),);
        /**
         Another template listing that must remove nothing either.
         */
        const destroyed = await runBeamCli({
          args: [
            'destroy',
            'absent',
          ],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(destroyed.exitCode,).not.toBe(0,);
        expect(Object.keys((await readBeamWorld({ state, },)).templates ?? {},).toSorted(),).toEqual([fresh.name, expired.name, worktreeName,].toSorted(),);
        /**
         Update output, which removes the expired template.
         */
        const updated = await runBeamCli({
          args: ['update',],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(updated.exitCode,).toBe(0,);
        expect(updated.stdout,).toContain(`removed the expired dev-tools template ${expired.name}`,);
        /**
         Templates left after update.
         */
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.templates ?? {},).toSorted(),).toEqual([fresh.name, worktreeName,].toSorted(),);
      },
    },),
    it({
      name: 'update ends with an error when the stored templates could not be listed, after its other work',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose template listing fails.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templateListFails: 'PERMISSION_DENIED for template list',
          },
        },);
        /**
         What this update printed.
         */
        const result = await runBeamCli({
          args: ['update',],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(result.exitCode,).not
          .toBe(0,);
        expect(result.stderr,).toContain('an expired one may still stand',);
        expect(result.stdout,).toContain('Beam manages images server-side',);
      },
    },),
    it({
      name: 'remove-image removes a dev-tools template and refuses a worktree template',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Fresh dev-tools template.
         */
        const fresh = devToolsTemplateOfAge({
          ageMs: HOUR_MS,
          nowMs: Date.now(),
        },);
        /**
         Worktree template that remove-image must not touch.
         */
        const worktreeName = 'wt-0123456789ab';
        /**
         State directory holding both.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templates: {
              [fresh.name]: fresh.record,
              [worktreeName]: true,
            },
          },
        },);
        /**
         Result of removing the worktree template through remove-image.
         */
        const refused = await runBeamCli({
          args: [
            'remove-image',
            worktreeName,
          ],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(refused.exitCode,).not.toBe(0,);
        expect(refused.stderr,).toContain('is a run-commit template, not an mvm dev-tools template',);
        /**
         Result of removing the dev-tools template.
         */
        const removed = await runBeamCli({
          args: [
            'remove-image',
            fresh.name,
          ],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(removed.exitCode,).toBe(0,);
        expect(removed.stdout,).toContain(`removed the Beam dev-tools template ${fresh.name}`,);
        expect(Object.keys((await readBeamWorld({ state, },)).templates ?? {},),).toEqual([worktreeName,],);
      },
    },),
    it({
      name: 'names every planted template with the mvm dev-tools prefix and every worktree template without it',
      fn: async () => {
        /**
         Sealed template name.
         */
        const name = beamDevToolsTemplateNameOf({
          digest: DIGEST,
          madeAtMs: 1_766_000_000_000,
        },);
        expect(name.startsWith(BEAM_DEVTOOLS_TEMPLATE_PREFIX,),).toBe(true,);
        expect(name.length,).toBe(24,);
        expect(name,).toContain(DIGEST.slice(
          0,
          8,
        ),);
        expect(isBeamDevToolsTemplateName(name,),).toBe(true,);
        expect(isBeamDevToolsTemplateName('wt-0123456789ab',),).toBe(false,);
      },
    },),
  ],
},);

//endregion Fixtures

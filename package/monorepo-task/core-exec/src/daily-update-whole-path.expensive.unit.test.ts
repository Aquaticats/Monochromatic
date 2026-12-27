/**
 The whole daily update path once, over a disposable repository with recording stand-ins for `gh`, `pants` and the
 compilers, and a notification service on a private bus: the update's commits, GitHub's results for the night before, the
 one issue for the crate that update broke, and no package check started here.

 No real issue can be opened: the repository has no remote and the stand-in `gh` is first on `PATH`. Nothing reaches
 the person's desktop: the update's session bus is a private one, whose notification service records each call.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { dailyUpdateGroups, } from '../dist/final/node/testing.mjs';

import {
  type RecordedGhCall,
  runWholePath,
} from './daily-update-whole-path-fixture.ts';
import { GUARDRAIL_BUNDLE_FILE, } from './daily-update-whole-path-checkout-programs-fixture.ts';
import {
  CARGO_LOCK,
  crateManifest,
  PNPM_LOCK,
  PNPM_WORKSPACE,
  RUST_CATALOG,
  SANDBOX_DEPS,
} from './daily-update-whole-path-scripts-fixture.ts';

/**
 Calls of one `gh` verb pair, such as `issue create`.

 @param calls - every call recorded

 @param verb - the first two arguments joined by a space

 @returns the matching calls
 */
function callsOf({
  calls,
  verb,
}: {
  readonly calls: readonly RecordedGhCall[];
  readonly verb: string;
},): readonly RecordedGhCall[] {
  return calls.filter(function matches(call,) {
    return call.args.slice(0, 2,)
      .join(' ',) === verb;
  },);
}

/**
 Subjects of the fixture's own commits, newest first.
 */
const EARLIER_SUBJECTS = [
  'fixture: the update of the night before',
  'fixture: older versions',
  'fixture: first commit',
];

await describe({
  name: 'the whole daily update path with stand-in gh and its notification read on a private bus',
  children: [
    it({
      name: 'opens one issue for the crate the update broke, none for the crate that was already red, and keeps both commits',

      fn: async () => {
        const result = await runWholePath({ cargoShadowSkipsLockWrite: false, ghExitCode: 0, hasGlobalToolchain: true, pnpmSkipsLockfileWrite: false, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.journal,).toContain('pants --no-pantsd export-codegen //:chromapm.rust-toolchain-file',);
        expect(result.journal,).toContain('pants --no-pantsd export-codegen //:chromapm.playwright-dockerfile-bun-pin',);
        expect(result.journal,).toContain('pants --no-pantsd export-codegen //:chromapm.playwright-dockerfile-image-pin',);
        expect(result.journal,).toContain(
          'pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps',
        );
        expect(result.journal,).toContain('fetch-rust-dependencies-that-are-missing.ts',);
        expect(result.commitSubjects.slice(0, 2,),).toEqual([
          'chore(*): daily update of the pnpm and Cargo dependency locks',
          'chore(toolchain): daily update of the repository toolchain lock',
        ],);
        expect(result.commitSubjects.length,).toBe(5,);
        const creates = callsOf({ calls: result.ghCalls, verb: 'issue create', },);
        expect(creates.length,).toBe(1,);
        const [create,] = creates;
        expect(create?.args,).toContain('needs-triage',);
        for (const request of result.ghCalls) {
          if (request.args[0] === 'issue')
            expect(request.environment.GH_REPO,).toBe('github.com/example/fixture',);
        }
        expect(create?.args.join(' ',),).toContain('package/a/broken-crate',);
        expect(create?.stdin,).toContain('package/a/broken-crate',);
        expect(create?.stdin,).not.toContain('package/c/red-crate',);
        expect(create?.stdin,).toContain('`zbus` 5.18.0 to 5.19.0',);
        expect(create?.stdin,).toContain('`rust` nightly-0 to nightly-1',);
        expect(create?.stdin,).toContain('ended with exit status 101',);
        expect(create?.stdin,).toContain('gh workflow run push-checks.yml --ref main --field checks=rust-lint',);
        expect(create?.stdin,).toContain('toolchain-daily-update package=package/a/broken-crate task=rust-lint',);
        expect(result.journal,).toContain('Package checks run on GitHub, in the workflow push-checks.yml',);
        expect(result.pendingText,).toBe('',);
        // The one notification of the run, as it arrived on the private bus.
        expect(result.notifications.map((notification,) => notification.summary,),).toEqual(['Daily update needs a look',],);
        expect(result.notifications[0]?.appName,).toBe('toolchain-daily-update',);
        expect(result.notifications[0]?.channel,).toBe('monochromatic-daily-update',);
        expect(result.notifications[0]?.body,).toContain('issue opened (https://github.com/example/fixture/issues/1)',);
        // The raised catalog floor, the manifests rendered from it and every lock that has to satisfy them land in one
        // commit: the group is the unit issue 6398 asks for.
        const dependency = result.commits.find(function isDependency(commit,) {
          return commit.subject === 'chore(*): daily update of the pnpm and Cargo dependency locks';
        },);
        expect([...dependency?.files ?? [],].toSorted(),).toEqual([
          'package/a/broken-crate/Cargo.lock',
          'package/a/broken-crate/Cargo.toml',
          'package/c/red-crate/Cargo.lock',
          'package/c/red-crate/Cargo.toml',
          'pnpm-lock.yaml',
          'pnpm-workspace.yaml',
          'rust-catalog.toml',
          'sandbox-deps.json',
        ],);
        for (const call of result.ghCalls) {
          expect(call.environment.GIT_ASKPASS,).toBe('',);
          expect(call.environment.GIT_TERMINAL_PROMPT,).toBe('0',);
          expect(call.environment.GH_PROMPT_DISABLED,).toBe('1',);
        }
      },
    },),
    it({
      name: 'starts no build and no test of any package: every pants call is one of the update\'s own targets',
      fn: async () => {
        const result = await runWholePath({ cargoShadowSkipsLockWrite: false, ghExitCode: 0, hasGlobalToolchain: true, pnpmSkipsLockfileWrite: false, },);
        const planned = new Set(dailyUpdateGroups({ globalLockPath: '/unused/chromapm.lock.json', },)
          .flatMap(group => group.steps.flatMap(step => step.commands.map(command => command.argv.at(-1,) ?? '',))),);
        expect(result.pantsCalls.length,).toBeGreaterThan(0,);
        expect(result.pantsCalls.filter(call => !(call.includes('export-codegen',) && planned.has(call.at(-1,) ?? '',))),)
          .toEqual([],);
        expect(result.compilerCalls,).toEqual([],);
        expect(result.journal,).not.toContain(':lint.',);
        expect(result.journal,).not.toContain(':test',);
      },
    },),
    it({
      name: 'runs to its end on a machine with no machine-global plan, and says in one line what is missing',
      fn: async () => {
        const result = await runWholePath({
          cargoShadowSkipsLockWrite: false,
          ghExitCode: 0,
          hasGlobalToolchain: false,
          pnpmSkipsLockfileWrite: false,
        },);
        expect(result.exitCode,).toBe(0,);
        // The one line names the file that is not there and what makes one.
        expect(result.journal,).toContain('machine-global toolchain: no plan at ',);
        expect(result.journal,).toContain('chromapm.plan.jsonc',);
        expect(result.journal,).toContain('chromapm only adds tools to a plan that already exists',);
        // Nothing of the run threw on the absent file, and nothing was written where the machine had nothing.
        expect(result.journal,).not.toContain('ENOENT',);
        expect(result.journal,).not.toContain('could not be read',);
        expect(result.globalPlanExists,).toBe(false,);
        expect(result.globalLockExists,).toBe(false,);
        // A machine with no machine-global toolchain is not a failed update: the group does nothing and says so.
        expect(result.journal,).toContain('group machine-global toolchain: unchanged (0 files committed)',);
        // The groups after it ran and landed, and GitHub's results were read after those commits.
        expect(result.commitSubjects,).toEqual([
          'chore(*): daily update of the pnpm and Cargo dependency locks',
          'chore(toolchain): daily update of the repository toolchain lock',
          ...EARLIER_SUBJECTS,
        ],);
        expect(callsOf({ calls: result.ghCalls, verb: 'issue create', },).length,).toBe(1,);
        expect(result.notifications.length,).toBe(1,);
        expect(result.notifications[0]?.body,).toContain('issue opened',);
      },
    },),
    it({
      name: 'keeps the night before waiting when gh fails, and still exits as the update did',
      fn: async () => {
        const result = await runWholePath({ cargoShadowSkipsLockWrite: false, ghExitCode: 1, hasGlobalToolchain: true, pnpmSkipsLockfileWrite: false, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.commitSubjects.length,).toBe(5,);
        expect(callsOf({ calls: result.ghCalls, verb: 'issue create', },).length,).toBe(0,);
        expect(result.pendingText,).toBe('',);
        // Nothing could be read, so the night before still waits, and this night's commits wait behind it.
        const { waiting, } = JSON.parse(result.checkStateText,) as {
          readonly waiting: readonly { readonly check: string; readonly commits: readonly string[]; }[];
        };
        expect(waiting.filter(entry => entry.check === 'rust-lint').map(entry => entry.commits.length),)
          .toEqual([1, result.commitSubjects.length - EARLIER_SUBJECTS.length,],);
        expect(result.journal,).toContain('error connecting to api.github.com',);
        expect(result.notifications.length,).toBe(1,);
        expect(result.notifications[0]?.body,).toContain('error connecting to api.github.com',);
      },
    },),
    it({
      name: 'lands no dependency lock when the install left the pnpm lock out of step with the catalog, and names it',
      fn: async () => {
        const result = await runWholePath({ cargoShadowSkipsLockWrite: false, ghExitCode: 0, hasGlobalToolchain: true, pnpmSkipsLockfileWrite: true, },);
        expect(result.exitCode,).toBe(1,);
        // The toolchain group still lands; only the dependency group's files go back.
        expect(result.commitSubjects,).toEqual([
          'chore(toolchain): daily update of the repository toolchain lock',
          ...EARLIER_SUBJECTS,
        ],);
        expect(result.journal,).toContain('ERR_PNPM_LOCKFILE_CONFIG_MISMATCH',);
        expect(result.journal,).toContain('pnpm install --frozen-lockfile',);
        expect(result.journal,).toContain('nothing from this group was landed',);
        expect(result.journal,).toContain('pnpm-workspace.yaml has ">=1.94", pnpm-lock.yaml has ">=1.93"',);
        // The desktop body is the journal's opening, so only the start is shown.
        expect(result.notifications.length,).toBe(1,);
        expect(result.notifications[0]?.body,).toContain('dependency locks',);
      },
    },),
    it({
      name: 'renews the mvm images after the commits land, leaves an unusable backend out, and ends well although one backend fails',
      fn: async () => {
        const result = await runWholePath({
          cargoShadowSkipsLockWrite: false,
          ghExitCode: 0,
          hasGlobalToolchain: true,
          mvmFailBackends: ['podman',],
          mvmUnusableBackends: ['beam',],
          pnpmSkipsLockfileWrite: false,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         Backends whose stand-in `mvm` update ran.
         */
        const backends = result.mvmCalls.map((call,) => call.backend,);
        expect(backends,).toContain('podman',);
        expect(backends,).toContain('gcloud',);
        expect(backends,).not.toContain('beam',);
        // Every call ran after the toolchain lock landed, with the daily update's run lock already released.
        for (const call of result.mvmCalls) {
          expect(call.args,).toEqual(['--backend', call.backend, 'update', '--only-what-changed',],);
          expect(call.lockExists,).toBe(false,);
          expect(call.lockText,).toContain('nightly-2',);
        }
        expect(result.journal,).toContain('mvm images: beam is left out: no Beam credentials are configured in ~/.beam/config.ini',);
        expect(result.journal,).toContain('mvm --backend podman update --only-what-changed',);
        expect(result.journal,).toContain('mvm: the podman update failed in the fixture',);
        expect(result.notifications[0]?.body,).toContain('mvm images: mvm --backend podman update failed in its unit mvm-daily-image-update-podman.service with exit status 1',);
        // The units ran at the lowest bake priority through systemd-run.
        for (const call of result.systemdRunCalls) {
          expect(call.args,).toContain('--property=CPUWeight=idle',);
          expect(call.args,).toContain('--property=IOWeight=1',);
          expect(call.args,).toContain('--collect',);
        }
      },
    },),
    it({
      name: 'lands no dependency file when an install reports success and leaves a Cargo lock stale after the floor moved',
      fn: async () => {
        const result = await runWholePath({ cargoShadowSkipsLockWrite: true, ghExitCode: 0, hasGlobalToolchain: true, pnpmSkipsLockfileWrite: false, },);
        expect(result.exitCode,).toBe(1,);
        // The toolchain group still lands; the raised floor, the manifests rendered from it and both locks go back.
        expect(result.commitSubjects,).toEqual([
          'chore(toolchain): daily update of the repository toolchain lock',
          ...EARLIER_SUBJECTS,
        ],);
        expect(result.journal,).toContain('cargo-shadow install --frozen-lockfile',);
        expect(result.journal,).toContain(
          'Frozen install failed: 1 Cargo.lock file(s) are present but need an update to satisfy their manifests.',
        );
        expect(result.journal,).toContain('- package/a/broken-crate',);
        expect(result.journal,).toContain('nothing from this group was landed',);
        // The floor, the manifests rendered from it and the locks are every one back to the text the first commit holds, so
        // `file-enforcer check` stays clean on the branch that carries the update.
        expect(result.dependencyFileTexts,).toEqual({
          'package/a/broken-crate/Cargo.lock': CARGO_LOCK,
          'package/a/broken-crate/Cargo.toml': crateManifest({ name: 'broken-crate', },),
          'package/c/red-crate/Cargo.lock': CARGO_LOCK,
          'package/c/red-crate/Cargo.toml': crateManifest({ name: 'red-crate', },),
          'pnpm-lock.yaml': PNPM_LOCK,
          'pnpm-workspace.yaml': PNPM_WORKSPACE,
          'rust-catalog.toml': RUST_CATALOG,
          'sandbox-deps.json': SANDBOX_DEPS,
        },);
        expect(result.notifications.length,).toBe(1,);
        expect(result.notifications[0]?.body,).toContain('dependency locks',);
      },
    },),
    it({
      name: 'commits the plugin bundle files GitHub built for the update commit, at their explicit paths',
      fn: async () => {
        /**
         Text the stand-in GitHub built for the guardrail plugin's committed bundle.
         */
        const builtBundle = '// rebuilt by the stand-in GitHub\n';
        const result = await runWholePath({
          cargoShadowSkipsLockWrite: false,
          ghExitCode: 0,
          hasGlobalToolchain: true,
          pnpmSkipsLockfileWrite: false,
          pluginBundles: {
            conclusion: 'failure',
            artifact: {
              path: GUARDRAIL_BUNDLE_FILE,
              text: builtBundle,
            },
          },
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.commitSubjects.slice(0, 3,),).toEqual([
          'chore(*): daily update of the plugin bundle files GitHub built',
          'chore(*): daily update of the pnpm and Cargo dependency locks',
          'chore(toolchain): daily update of the repository toolchain lock',
        ],);
        expect(result.commits[0]?.files,).toEqual([GUARDRAIL_BUNDLE_FILE,],);
        expect(result.pluginBundleText,).toBe(builtBundle,);
        expect(result.journal,).toContain('plugin bundles: committed package/claude-code-plugin/guardrail/bundle/node/index.mjs',);
      },
    },),
  ],
},);

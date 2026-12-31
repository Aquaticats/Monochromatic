/**
 Installing the Android app's tools through `chromapm` from a narrowed plan beside a copy of the committed lock.

 The `chromapm` here is a stand-in: it records what it was asked and writes the environment file the way
 `chromapm install` wrote `.cache/chromapm.env.json` in this repository on 2026-12-24, with made-up paths. That the real
 program rewrites the lock from the narrowed plan with every locked row unchanged was seen with chromapm 0.3.0-alpha.14 on
 the same day.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  ANDROID_APP_TOOLS,
  installAndroidAppToolchain,
  planOfTools,
} from '../dist/final/node/ci-push-checks-android-app-testing.mjs';

/**
 The repository's own plan, which the narrowed one is made from.
 */
const REPOSITORY_PLAN = fileURLToPath(new URL('../../../../chromapm.plan.jsonc', import.meta.url,),);

/**
 One call of the stand-in.
 */
type Call = {
  readonly args: readonly string[];
  readonly cwd: string;
  readonly capture: boolean;
};

/**
 Installs into a disposable checkout with a stand-in `chromapm` that declares the given environment.

 @param environment - what the stand-in's install declares

 @param tools - the tools the install is asked for; every app tool when omitted

 @returns what was asked of it, what the install left, and the narrowed plan it was given

 @example
 ```ts
 await installWith({ environment: {} });
 ```
 */
async function installWith({
  environment,
  tools,
}: {
  readonly environment: Readonly<Record<string, string>>;
  readonly tools?: readonly string[];
},) {
  /**
   A disposable folder for the checkout and the work folder, removed when this returns.
   */
  await using directory = await usingTempDirectory({ prefix: 'android-app-toolchain-', },);
  /**
   The calls, in order.
   */
  const calls: Call[] = [];
  /**
   The checkout, with the repository's plan and a stand-in lock that the install only copies.
   */
  const checkout = join(
    directory.path,
    'checkout',
  );
  /**
   The folder the narrowed plan goes into.
   */
  const work = join(
    directory.path,
    'work',
  );
  await mkdir(checkout,);
  /**
   The repository's plan, which the stand-in checkout holds.
   */
  const planText = await readFile(
    REPOSITORY_PLAN,
    'utf8',
  );
  await Promise.all([
    writeFile(
      join(
        checkout,
        'chromapm.plan.jsonc',
      ),
      planText,
    ),
    writeFile(
      join(
        checkout,
        'chromapm.lock.json',
      ),
      'the committed lock',
    ),
  ],);
  /**
   What the install left.
   */
  const toolchain = await installAndroidAppToolchain({
    checkout,
    work,
    ...(tools === undefined ? {} : { tools, }),
    async chromapm(call: Call,) {
      calls.push(call,);
      if (call.args
        .includes('--frozen-lockfile',)) {
        /**
         Where `chromapm install` writes what its tools declare.
         */
        const cache = join(
          call.cwd,
          '.cache',
        );
        await mkdir(cache,);
        await writeFile(
          join(
            cache,
            'chromapm.env.json',
          ),
          JSON.stringify(environment,),
        );
      }
      return call.args[0] === 'bin' ? '/work/.cache/chromapm-bin\n' : '';
    },
  },);
  return {
    calls,
    toolchain,
    work,
    plan: await readFile(
      join(
        work,
        'chromapm.plan.jsonc',
      ),
      'utf8',
    ),
    lock: await readFile(
      join(
        work,
        'chromapm.lock.json',
      ),
      'utf8',
    ),
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: planOfTools.name,
      children: [
        it({
          name: 'finds every tool the Android checks name in the repository\'s plan, and keeps those alone',
          fn: async () => {
            /**
             The narrowed plan.
             */
            const narrowed = JSON.parse(planOfTools({
              planText: await readFile(
                REPOSITORY_PLAN,
                'utf8',
              ),
              tools: ANDROID_APP_TOOLS,
            },),) as { readonly schemaVersion: number; readonly tools: Readonly<Record<string, unknown>>; };
            expect(Object.keys(narrowed.tools,),).toStrictEqual([...ANDROID_APP_TOOLS,],);
            expect(narrowed.schemaVersion,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'keeps every tool a kept tool is installed through',
          fn: async () => {
            /**
             The repository's plan.
             */
            const plan = JSON.parse(planOfTools({
              planText: await readFile(
                REPOSITORY_PLAN,
                'utf8',
              ),
              tools: ANDROID_APP_TOOLS,
            },),) as { readonly tools: Readonly<Record<string, { readonly route: string; }>>; };
            /**
             What each route of the plan installs through.
             */
            const installers: Readonly<Record<string, readonly string[]>> = {
              'bin-sourced': ['bin',],
              'cargo-binstall': ['cargo-binstall', 'rust',],
            };
            /**
             Each installer a kept tool needs and the list lacks.
             */
            const missing = Object.values(plan.tools,)
              .flatMap(function installersOf(tool,): readonly string[] {
                return installers[tool.route] ?? [];
              },)
              .filter(function isMissing(installer: string,): boolean {
                return !ANDROID_APP_TOOLS.includes(installer,);
              },);
            expect(missing,).toStrictEqual([],);
          },
        },),
        it({
          name: 'asks of Rust only the Android targets, and no component that only other packages use',
          fn: async () => {
            /**
             The Rust entry of the narrowed plan.
             */
            const { rust, } = (JSON.parse(planOfTools({
              planText: await readFile(
                REPOSITORY_PLAN,
                'utf8',
              ),
              tools: ['rust',],
            },),) as {
              readonly tools: {
                readonly rust: {
                  readonly bins: readonly string[];
                  readonly options: {
                    readonly rustComponents: readonly string[];
                    readonly rustTargets: readonly string[];
                  };
                };
              };
            }).tools;
            expect(rust.options.rustTargets,).toStrictEqual(['aarch64-linux-android', 'x86_64-linux-android',],);
            expect(rust.options.rustComponents,).toContain('clippy',);
            expect(rust.options.rustComponents,).toContain('rustfmt',);
            expect(rust.options.rustComponents,).not.toContain('rustc-dev',);
            expect(rust.options.rustComponents,).not.toContain('llvm-tools',);
            expect(rust.bins,).toContain('cargo-clippy',);
          },
        },),
        it({
          name: 'names a wanted tool the plan lacks',
          fn: async () => {
            let caught: unknown;
            try {
              planOfTools({
                planText: '{ // a note\n "tools": { "java": {}, }, }',
                tools: ['java', 'no-such-tool',],
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(String(caught,),).toContain('no-such-tool',);
          },
        },),
      ],
    },),
    describe({
      name: installAndroidAppToolchain.name,
      children: [
        it({
          name: 'rewrites the lock from the narrowed plan offline, installs from it frozen, and hands on the environment and the program folder',
          fn: async () => {
            /**
             What a full declaration leaves.
             */
            const left = await installWith({
              environment: {
                ANDROID_HOME: '/store/android-sdk',
                JAVA_HOME: '/store/java',
                RUSTUP_TOOLCHAIN: 'nightly-2000-01-01',
              },
            },);
            expect(left.calls
              .map(function argumentsOf({ args, },): string {
                return args.join(' ',);
              },),).toStrictEqual([
                'install --lockfile-only --offline --no-frozen-lockfile',
                'install --frozen-lockfile',
                'bin',
              ],);
            expect(left.calls
              .every(function ranThere({ cwd, },): boolean {
                return cwd === left.work;
              },),).toBe(true,);
            expect(left.lock,).toBe('the committed lock',);
            expect(left.plan,).not.toContain('"bun"',);
            expect(left.toolchain
              .binFolder,).toBe('/work/.cache/chromapm-bin',);
            expect(left.toolchain
              .environment
              .JAVA_HOME,).toBe('/store/java',);
          },
        },),
        it({
          name: 'installs only the tools one leg needs and requires only the environment those tools declare',
          fn: async () => {
            /**
             What a JDK-only leg leaves.
             */
            const left = await installWith({
              environment: { JAVA_HOME: '/store/java', },
              tools: ['java',],
            },);
            const narrowed = JSON.parse(left.plan,) as { readonly tools: Readonly<Record<string, unknown>>; };
            expect(Object.keys(narrowed.tools,),).toStrictEqual(['java',],);
            expect(left.toolchain.environment.JAVA_HOME,).toBe('/store/java',);
          },
        },),
        it({
          name: 'refuses a JDK-only leg whose install declared no JDK',
          fn: async () => {
            let caught: unknown;
            try {
              await installWith({ environment: {}, tools: ['java',], },);
            }
            catch (error) {
              caught = error;
            }
            expect(String(caught,),).toContain('JAVA_HOME',);
          },
        },),
        it({
          name: 'refuses an install that declared no SDK, JDK or toolchain, rather than leaving the runner image\'s own',
          fn: async () => {
            let caught: unknown;
            try {
              await installWith({ environment: { JAVA_HOME: '/store/java', }, },);
            }
            catch (error) {
              caught = error;
            }
            expect(String(caught,),).toContain('ANDROID_HOME, RUSTUP_TOOLCHAIN',);
          },
        },),
      ],
    },),
  ],
},);

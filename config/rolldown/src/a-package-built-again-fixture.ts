/**
 A throwaway package of each flavor, and its build run as the package's build task runs it: the real Rolldown command in a
 process of its own, with the flavor's built config and one added plugin that stops the build at three hooks until the
 test process says go on.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import {
  fileURLToPath,
  pathToFileURL,
} from 'node:url';

//region What each flavor builds

/**
 This package's folder, whose built configs the fixtures import.
 */
const PACKAGE_ROOT = join(
  import.meta.dirname,
  '..',
);

/**
 The bundler's own built entry point.
 */
const ROLLDOWN_ENTRY = fileURLToPath(import.meta.resolve('rolldown',),);

/**
 The command a package's build task runs.
 */
const ROLLDOWN_COMMAND = join(
  dirname(ROLLDOWN_ENTRY,),
  '..',
  'bin',
  'cli.mjs',
);

/**
 Longest one build of a two-module fixture may take before it is stopped.
 */
const BUILD_DEADLINE_MILLISECONDS = 60_000;

/**
 One flavor: the built module a fixture's config re-exports, the source it starts from and the folder it writes.
 */
export type Flavor = {
  readonly name: string;
  readonly importsConfig: (moduleUrl: string,) => string;
  readonly builtModule: string;
  readonly entry: string;
  readonly outputFolder: string;
};

/**
 Lines that import a flavor's default config.

 @param moduleUrl - the built module

 @returns source naming `config`
 */
function importsDefault(moduleUrl: string,): string {
  return `import config from '${moduleUrl}';`;
}

/**
 The three flavors a package's build extends.
 */
export const FLAVORS: readonly Flavor[] = [
  {
    name: 'browser (neutral)',
    importsConfig: importsDefault,
    builtModule: 'dist/final/node/index.mjs',
    entry: 'src/index.ts',
    outputFolder: 'dist/final/neutral',
  },
  {
    name: 'client',
    importsConfig: importsDefault,
    builtModule: 'dist/final/node/index.client.mjs',
    entry: 'src/client.ts',
    outputFolder: 'dist/client',
  },
  {
    name: 'Node',
    importsConfig: function importsNodeConfig(moduleUrl: string,): string {
      return `import { nodeConfig } from '${moduleUrl}';\nconst config = nodeConfig();`;
    },
    builtModule: 'dist/final/node/index.node.mjs',
    entry: 'src/index.ts',
    outputFolder: 'dist/final/node',
  },
];

/**
 The plugin the fixture adds: it stops the build at three hooks until the test process answers.
 */
const PAUSING_PLUGIN = `function pauseAt(hook) {
  if (process.send === undefined) return undefined;
  return new Promise((resolve) => {
    process.once('message', resolve);
    process.send(hook);
  });
}
export const pausing = {
  name: 'fixture:pauses-until-the-test-has-read',
  renderStart: () => pauseAt('renderStart'),
  generateBundle: () => pauseAt('generateBundle'),
  writeBundle: () => pauseAt('writeBundle'),
};
`;

//endregion What each flavor builds

//region Fixtures

/**
 Write a throwaway package of one flavor, whose lazily imported module gives the build a second file with a hashed name.

 @param root - the package's folder

 @param flavor - flavor

 @param build - text that tells one build's output from another's

 @example
 ```ts
 await writeSources({ root, flavor, build: 'first build' });
 ```
 */
export async function writeSources({
  root,
  flavor,
  build,
}: {
  readonly root: string;
  readonly flavor: Flavor;
  readonly build: string;
},): Promise<void> {
  await mkdir(
    join(
      root,
      'src',
    ),
    { recursive: true, },
  );
  await Promise.all([
    writeFile(
      join(
        root,
        'package.json',
      ),
      '{ "name": "fixture", "type": "module" }\n',
    ),
    writeFile(
      join(
        root,
        'pausing.mjs',
      ),
      PAUSING_PLUGIN,
    ),
    writeFile(
      join(
        root,
        'rolldown.config.mjs',
      ),
      `${flavor.importsConfig(pathToFileURL(join(
        PACKAGE_ROOT,
        flavor.builtModule,
      ),)
        .href,)}
import { pausing } from './pausing.mjs';
export default { ...config, plugins: [...config.plugins, pausing] };
`,
    ),
    writeFile(
      join(
        root,
        flavor.entry,
      ),
      `export const marker: string = '${build}';
export async function load(): Promise<unknown> {
  return await import('./lazy.ts');
}
`,
    ),
    writeFile(
      join(
        root,
        'src/lazy.ts',
      ),
      `export const lazy: string = '${build}';\n`,
    ),
  ],);
}

/**
 Every file of a folder with its text, by name; a folder that is not there holds none.

 @param folder - folder

 @returns texts by name

 @example
 ```ts
 const last = await filesOf(join(root, 'dist/client'));
 ```
 */
export async function filesOf(folder: string,): Promise<ReadonlyMap<string, string>> {
  /**
   Names in the folder.
   */
  const names = await readdir(folder,);
  /**
   Each name with its text.
   */
  const texts = await Promise.all(names.toSorted()
    .map(async function withText(name: string,) {
      return [
        name,
        await readFile(
          join(
            folder,
            name,
          ),
          'utf8',
        ),
      ] as const;
    },),);
  return new Map(texts,);
}

//endregion Fixtures

//region Running a build

/**
 A build of a fixture package that is running.
 */
export type RunningBuild = {
  /**
   The build's exit code once it has ended, `null` when it was killed.
   */
  readonly ended: Promise<unknown>;
  readonly kill: () => void;
};

/**
 Start the fixture's build.

 @param root - fixture package

 @param atStop - what to do at each hook the build stops at, before it goes on

 @returns the running build

 @example
 ```ts
 const code = await startBuild({ root }).ended;
 ```
 */
export function startBuild({
  root,
  atStop,
}: {
  readonly root: string;
  readonly atStop?: (hook: string,) => Promise<void>;
},): RunningBuild {
  /**
   The build's process.
   */
  const build = spawn(
    process.execPath,
    [
      ROLLDOWN_COMMAND,
      '--configLoader',
      'native',
      '--config',
      'rolldown.config.mjs',
    ],
    {
      cwd: root,
      stdio: [
        'ignore',
        'ignore',
        'inherit',
        'ipc',
      ],
      timeout: BUILD_DEADLINE_MILLISECONDS,
    },
  );
  build.on(
    'message',
    function atHook(hook: unknown,): void {
      if ((typeof hook) !== 'string') return;
      void (async function actThenContinue(): Promise<void> {
        await atStop?.(hook,);
        build.send('continue',);
      })();
    },
  );
  /**
   Wait for the process to end.

   @returns its exit code
   */
  async function ending(): Promise<unknown> {
    /**
     What the process's end reported: its exit code first.
     */
    const exit: readonly unknown[] = await once(
      build,
      'exit',
    );
    /**
     The exit code, `null` for a killed process.
     */
    const [code,] = exit;
    return code;
  }
  return {
    ended: ending(),
    kill: function killBuild(): void {
      build.kill('SIGKILL',);
    },
  };
}

/**
 Build a fixture once from start to end.

 @param root - fixture package

 @throws Error when the build fails

 @example
 ```ts
 await buildOnce(root);
 ```
 */
export async function buildOnce(root: string,): Promise<void> {
  /**
   How it ended.
   */
  const code = await startBuild({ root, },)
    .ended;
  if (code !== 0) throw new Error(`the fixture's build ended with ${String(code,)}`,);
}

/**
 A build that waits at one hook until it is released.
 */
export type HeldBuild = RunningBuild & {
  /**
   Settles when the build waits at the hook, or has ended without reaching it.
   */
  readonly reached: Promise<void>;
  readonly release: () => void;
};

/**
 Start the fixture's build and have it wait at one hook.

 @param root - fixture package

 @param hook - hook it waits at; at the others it goes on at once

 @returns the held build

 @example
 ```ts
 const first = startHeldBuild({ root, hook: 'writeBundle' });
 await first.reached;
 first.release();
 ```
 */
export function startHeldBuild({
  root,
  hook,
}: {
  readonly root: string;
  readonly hook: string;
},): HeldBuild {
  /**
   Settles when the build is at the hook.
   */
  const reached = Promise.withResolvers<void>();
  /**
   Settles when the test lets the build go on.
   */
  const released = Promise.withResolvers<void>();
  /**
   The build.
   */
  const build = startBuild({
    root,
    atStop: async function waitAtTheHook(stoppedAt: string,): Promise<void> {
      if (stoppedAt !== hook) return;
      reached.resolve();
      await released.promise;
    },
  },);
  /**
   Settle `reached` for a build that ended before the hook, so nothing waits for it for ever.

   @returns the exit code
   */
  async function ending(): Promise<unknown> {
    /**
     How it ended.
     */
    const code = await build.ended;
    reached.resolve();
    return code;
  }
  return {
    kill: build.kill,
    ended: ending(),
    reached: reached.promise,
    release: function releaseBuild(): void {
      released.resolve();
    },
  };
}

//endregion Running a build

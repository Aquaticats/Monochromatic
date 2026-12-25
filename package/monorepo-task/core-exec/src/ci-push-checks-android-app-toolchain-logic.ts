/**
 Installing what the Android app's host checks are built with, from the repository's own lock, through `chromapm`.

 `chromapm install` converges every tool of the plan it reads, and a name on its command line does not narrow that; the
 whole repository plan took 4 minutes 22 seconds in the Android job of run 50713146799. So the job gives chromapm a plan
 that holds only these tools, beside a copy of the committed lock: chromapm rewrites the lock from that plan offline,
 keeping every locked version and digest, and installs from the result. Nothing here chooses a version or a download.

 On a runner `CI` is set, and there chromapm takes `--lockfile-only` as a check of the lock, which ended the first run of
 this job (run 51679275438), so the rewrite says `--no-frozen-lockfile`.

 @module
 */

import {
  copyFile,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { ANDROID_APP_TOOLS, } from './ci-push-checks-android-app-tools.ts';
import { stripJsonComments, } from './rust-closure-preparation-repository.ts';

//region What the checks need

/**
 The environment name each locked tool's later steps need, by the tool that declares it.
 */
const REQUIRED_NAMES_OF_TOOL: Readonly<Record<string, string>> = {
  'android-sdk': 'ANDROID_HOME',
  java: 'JAVA_HOME',
  rust: 'RUSTUP_TOOLCHAIN',
};

/**
 The file name of the plan.
 */
const PLAN_FILE = 'chromapm.plan.jsonc';
/**
 The file name of the lock.
 */
const LOCK_FILE = 'chromapm.lock.json';
/**
 Where `chromapm install` writes the environment its tools declare, below the folder it ran in.
 */
const ENVIRONMENT_FILE = join(
  '.cache',
  'chromapm.env.json',
);

//endregion What the checks need

/**
 A parsed JSON value as an object with named fields, or an empty one when it is none.

 @param value - the value

 @returns its fields

 @example
 ```ts
 recordOf(1); // {}
 ```
 */
function recordOf(value: unknown,): Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null) ? Object.fromEntries(Object.entries(value,),) : {};
}

/**
 The repository's plan with only some of its tools.

 @param planText - `chromapm.plan.jsonc` as the repository holds it

 @param tools - the tool ids to keep

 @returns the narrowed plan as JSON

 @throws {@link Error} When the plan names no tools, or lacks one of the wanted ids

 @example
 ```ts
 planOfTools({ planText: '{ "tools": { "java": {}, "bun": {} } }', tools: ['java'] });
 ```
 */
export function planOfTools({
  planText,
  tools,
}: {
  readonly planText: string;
  readonly tools: readonly string[];
},): string {
  /**
   The whole plan.
   */
  const plan = recordOf(
    JSON.parse(stripJsonComments(planText,),),
  );
  /**
   Its tools.
   */
  const all = recordOf(plan.tools,);
  /**
   The wanted ids the plan lacks.
   */
  const missing = tools.filter(function isMissing(tool: string,): boolean {
    return !Object.hasOwn(
      all,
      tool,
    );
  },);
  if (missing.length > 0) {
    throw new Error(`${PLAN_FILE} has no tool named ${missing.join(', ',)}; the Android app's checks install exactly these, so rename them in ANDROID_APP_TOOLS or add them to the plan`,);
  }
  return `${JSON.stringify(
    {
      ...plan,
      tools: Object.fromEntries(tools.map(function entryOf(tool: string,) {
        return [
          tool,
          all[tool],
        ];
      },),),
    },
    undefined,
    2,
  )}\n`;
}

/**
 What installing the toolchain leaves for the job's later steps.
 */
export type AndroidAppToolchain = {
  /**
   The environment the installed tools declare.
   */
  readonly environment: Readonly<Record<string, string>>;
  /**
   The folder that holds their programs, for `PATH`.
   */
  readonly binFolder: string;
};

/**
 Installs the Android app's tools from the checkout's plan and lock, in a folder of their own.

 @param checkout - the repository

 @param work - an empty folder outside it for the narrowed plan

 @param tools - the tools this job's tasks need; the whole app tool set when omitted

 @param chromapm - runs `chromapm` with these words in a folder and answers its standard output

 @returns the declared environment and the program folder

 @throws {@link Error} When chromapm declares no environment the later steps need

 @example
 ```ts
 await installAndroidAppToolchain({ checkout, work, tools: ['java'], chromapm });
 ```
 */
export async function installAndroidAppToolchain({
  checkout,
  work,
  tools = ANDROID_APP_TOOLS,
  chromapm,
}: {
  readonly checkout: string;
  readonly work: string;
  readonly tools?: readonly string[];
  readonly chromapm: (request: {
    readonly args: readonly string[];
    readonly cwd: string;
    readonly capture: boolean;
  },) => Promise<string>;
},): Promise<AndroidAppToolchain> {
  await mkdir(
    work,
    { recursive: true, },
  );
  await writeFile(
    join(
      work,
      PLAN_FILE,
    ),
    planOfTools({
      planText: await readFile(
        join(
          checkout,
          PLAN_FILE,
        ),
        'utf8',
      ),
      tools,
    },),
  );
  await copyFile(
    join(
      checkout,
      LOCK_FILE,
    ),
    join(
      work,
      LOCK_FILE,
    ),
  );
  await chromapm({
    args: [
      'install',
      '--lockfile-only',
      '--offline',
      // Without it chromapm only checks the lock on a runner, and refuses the narrowed plan.
      '--no-frozen-lockfile',
    ],
    cwd: work,
    capture: false,
  },);
  await chromapm({
    args: [
      'install',
      '--frozen-lockfile',
    ],
    cwd: work,
    capture: false,
  },);
  /**
   What the install declared.
   */
  const declared = recordOf(
    JSON.parse(await readFile(
      join(
        work,
        ENVIRONMENT_FILE,
      ),
      'utf8',
    ),),
  );
  /**
   The declared names that carry a value.
   */
  const environment: Readonly<Record<string, string>> = Object.fromEntries(Object.keys(declared,)
    .flatMap(function entryOf(name: string,): readonly (readonly [
      string,
      string
    ])[] {
      /**
       The value declared under the name.
       */
      const value = declared[name];
      return (((typeof value) === 'string') && (value !== '')) ? [[
        name,
        value,
      ],] : [];
    },),);
  /**
   The names the later steps need and the install did not declare.
   */
  const absent = tools.flatMap(function requiredOf(tool: string,): readonly string[] {
    /**
     The environment variable this tool must declare, when it has one.
     */
    const name = REQUIRED_NAMES_OF_TOOL[tool];
    return ((name === undefined) || Object.hasOwn(environment, name,)) ? [] : [name,];
  },);
  if (absent.length > 0) {
    throw new Error(`chromapm install declared no ${absent.join(', ',)} in ${ENVIRONMENT_FILE}, so Gradle and cargo-ndk would use the runner image's own tools instead of the locked ones`,);
  }
  return {
    environment,
    binFolder: (await chromapm({
      args: ['bin',],
      cwd: work,
      capture: true,
    },)).trim(),
  };
}

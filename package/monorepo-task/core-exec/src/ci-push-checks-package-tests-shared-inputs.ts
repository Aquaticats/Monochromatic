/**
 The inputs that select every package's tests, and the two lock files the check reads by their content instead. A change
 to a workflow or a composite action selects only the packages that declare they read it, and the rest of the plan's
 shared inputs select by what each package declares and depends on.

 @module
 */

/**
 The root `BUILD`, which declares every tool a target runs and the preparation the job runs.
 */
const ROOT_BUILD_PATH = 'BUILD';

/**
 The package of the compiler options every package's `tsconfig.json` extends.
 */
const SHARED_COMPILER_OPTIONS_FOLDER = 'package/config/typescript/';

/**
 The lock of the workspace's dependencies, whose change reaches the packages whose resolved dependencies changed.
 */
export const PNPM_LOCK_PATH = 'pnpm-lock.yaml';

/**
 The lock of the repository's tools.
 */
export const TOOL_LOCK_PATH = 'chromapm.lock.json';

/**
 The entries of the tool lock that run a test: the Node that runs it, the pnpm that installs for it and the Pants that
 starts it. The other tools the lock pins run no TypeScript test, and the lock changes many times a day.
 */
const TOOLS_THAT_RUN_TESTS: readonly string[] = [
  'node',
  'pnpm',
  'pants',
];

/**
 The inputs every test declares that this check reads by their content rather than selecting every package: the two lock
 files.
 */
export const INPUTS_READ_BY_CONTENT: ReadonlySet<string> = new Set([
  PNPM_LOCK_PATH,
  TOOL_LOCK_PATH,
],);

/**
 The inputs that select every package's type check and tests beside those the root `BUILD` declares for every test and
 the files the job itself runs: the root `BUILD`, whose targets the job runs, and the folder of the compiler options every
 package's type check reads, which some packages take without declaring the dependency.
 */
export const PACKAGE_TESTS_SHARED_INPUT_PATTERNS: readonly string[] = [
  ROOT_BUILD_PATH,
  SHARED_COMPILER_OPTIONS_FOLDER,
];

/**
 The entries of the tool lock that run a test, as one text, or nothing when the lock cannot be read.

 @param text - the tool lock's text

 @returns the entries as JSON text, or an empty string for a text that is no tool lock

 @example
 ```ts
 testToolsOf('{"tools":{"node":{"version":"26.0.0"}}}');
 ```
 */
export function testToolsOf(text: string,): string {
  try {
    /**
     The lock as a value.
     */
    const lock: unknown = JSON.parse(text,);
    if (((typeof lock) !== 'object') || (lock === null)
      || (!('tools' in lock))) return '';
    /**
     The lock's tool rows.
     */
    const { tools, } = lock;
    if (((typeof tools) !== 'object') || (tools === null)) return '';
    return JSON.stringify(TOOLS_THAT_RUN_TESTS.map(function rowOf(name: string,): unknown {
      return Reflect.get(
        tools,
        name,
      ) ?? null;
    },),);
  }
  catch (error) {
    // A lock that is not JSON reads as no tool lock, which the caller answers by testing every package.
    void String(error,);
    return '';
  }
}

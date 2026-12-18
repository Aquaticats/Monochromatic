/**
 Builds the environment a Node child needs to write V8 coverage files.

 Under `NODE_OPTIONS=--permission-audit` or `--permission`,
 Node starts without an inspector,
 so `NODE_V8_COVERAGE` writes nothing and says nothing.
 This adds `--allow-inspector` to the child's own `NODE_OPTIONS` only when a
 permission flag is present and the grant is missing,
 keeping every other flag the session set;
 the parent's environment is never changed.
 The record is
 `doc/troubleshooting/node-permission-audit-leaves-node-without-an-inspector-so-v8-coverage-writes-nothing.md`.

 Import it by its own subpath, `@monochromatic-dev/test-harness-core/ts/node-v8-coverage-child-environment.ts`
 (the TypeScript source entry) or `@monochromatic-dev/test-harness-core/node-v8-coverage-child-environment`
 (the built Node entry).
 It is not re-exported from `index.ts`, because the platform-neutral build must
 load in browsers.

 @module
 */

//region Options

/**
 Node options that turn on the permission model, either in audit or enforcing
 mode, and with it the missing-inspector restriction.
 */
const PERMISSION_MODEL_FLAGS: ReadonlySet<string> = new Set([
  '--permission',
  '--permission-audit',
],);

/**
 The flag that lets a permission-model Node process create its inspector, and
 so its V8 coverage agent.
 */
const INSPECTOR_GRANT_FLAG = '--allow-inspector';

//endregion Options

//region Node options

/**
 Adds the inspector grant to an already-set `NODE_OPTIONS` when the permission
 model is enabled and the grant is missing.

 @param nodeOptions - value of the parent's `NODE_OPTIONS`

 @returns the unchanged value when no permission flag is present or the grant
   is already there, and otherwise the value with the grant appended

 @example
 ```ts
 nodeOptionsWithInspectorGrant('--permission-audit');
 // '--permission-audit --allow-inspector'
 ```
 */
function nodeOptionsWithInspectorGrant(
  nodeOptions: string,
): string {
  /**
   Whitespace-separated option words; a quoted value stays whole and holds no
   permission flag of its own.
   */
  const words = nodeOptions.split(' ',);
  /**
   Whether the session runs Node under the permission model.
   */
  const usesPermissionModel = words.some(function isPermissionFlag(word) {
    return PERMISSION_MODEL_FLAGS.has(word,);
  },);
  if (!usesPermissionModel)
    return nodeOptions;
  if (words.includes(INSPECTOR_GRANT_FLAG,))
    return nodeOptions;
  return `${nodeOptions} ${INSPECTOR_GRANT_FLAG}`;
}

//endregion Node options

//region Child environment

/**
 Builds a coverage child's environment from the parent's without touching the
 parent.

 @param coverageDirectory - directory to hand the child through
   `NODE_V8_COVERAGE`

 @param environment - environment the child starts from, with any
   caller-specific variables already merged

 @returns a new environment with `NODE_V8_COVERAGE` set and the inspector grant
   added to `NODE_OPTIONS` when the permission model would otherwise hide the
   inspector

 @example
 ```ts
 execFileSync(process.execPath, ['src/coverage-driver.ts'], {
   env: nodeV8CoverageChildEnvironment({ coverageDirectory: dir, environment: process.env }),
 });
 ```
 */
export function nodeV8CoverageChildEnvironment({
  coverageDirectory,
  environment,
}: {
  readonly coverageDirectory: string;
  readonly environment: NodeJS.ProcessEnv;
},): NodeJS.ProcessEnv {
  /**
   New environment object for the child, never the parent's.
   */
  const childEnvironment: NodeJS.ProcessEnv = {
    ...environment,
    NODE_V8_COVERAGE: coverageDirectory,
  };
  /**
   Session options read from the parent environment before any rewrite.
   */
  const currentOptions = environment.NODE_OPTIONS;
  if (currentOptions !== undefined)
    childEnvironment.NODE_OPTIONS = nodeOptionsWithInspectorGrant(currentOptions,);
  return childEnvironment;
}

//endregion Child environment

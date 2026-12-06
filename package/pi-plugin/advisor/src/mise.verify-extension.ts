/**
 Verifies the built Advisor extension registers the resources Pi expects and that
 its tool exposes the focused-question parameter.

 The extension interface this file hands the built factory is the shared fake host,
 typed whole against the installed Pi, so a member Pi adds is a compile error in
 that package instead of drift hidden behind a partial fake here. What only this
 package asserts, the schema its own tool declares, stays here and runs after the
 host has recorded the registration.

 @module
 */

import {
  verifyBuiltExtension,
  type FakeExtensionHost,
  type RecordedTool,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';

//region Constants

/**
 URL of the built file Pi loads, as this package's own build wrote it.
 */
const BUILT_EXTENSION_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/**
 Name the Advisor tool is registered under.
 */
const ADVISOR_TOOL_NAME = 'advisor';

/**
 Name of the focused-question parameter the Advisor tool's schema must declare.
 */
const QUESTION_PARAMETER_NAME = 'question';

/**
 Registrations the built extension must make, in the names a verification compares:
 every registration it makes.
 */
const EXPECTED_REGISTRATIONS = [
  `tool:${ADVISOR_TOOL_NAME}`,
  'command:advisor',
  'renderer:pi-advisor.review',
  'event:session_start',
  'event:before_agent_start',
  'event:tool_result',
  'event:session_shutdown',
] as const;

//endregion Constants

//region Reading the parameter schema

/**
 Detects an object whose members can be read by name.

 The host keeps a tool's parameter schema as `unknown`, because it records the
 definition Pi was given without naming any one tool's schema type, so this package
 narrows the schema with the guards its own tool's shape answers.

 @param value - value read out of a recorded tool

 @returns whether the value is a record

 @example
 ```typescript
 isRecord({ properties: {} }); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Reads whether one registered tool's parameter schema declares a named parameter.

 The package registers its tool with one TypeBox object, whose `properties` member
 holds one entry per parameter, so the presence of the name is the whole check.

 @param tool - tool the host recorded

 @param parameterName - parameter the schema must declare

 @returns whether the schema declares the parameter

 @example
 ```typescript
 schemaDeclaresParameter({ tool, parameterName: QUESTION_PARAMETER_NAME });
 ```
 */
function schemaDeclaresParameter(
  {
    tool,
    parameterName,
  }: {
    readonly tool: RecordedTool;
    readonly parameterName: string;
  },
): boolean {
  /**
   Parameter schema the tool declared, as the host recorded it.
   */
  const schema = tool.parameters;
  if (!isRecord(schema,))
    return false;
  /**
   Schema with its members destructured, so the parameter map is read once.
   */
  const { properties, } = schema;
  if (!isRecord(properties,))
    return false;
  return parameterName in properties;
}

/**
 Returns the Advisor tool out of the tools the host recorded.

 @param tools - tools the built extension registered

 @returns the recorded Advisor tool

 @throws when the built extension registered no tool under the Advisor name
 */
function advisorToolOrThrow(tools: readonly RecordedTool[],): RecordedTool {
  for (const tool of tools) {
    if (tool.name
      === ADVISOR_TOOL_NAME)
      return tool;
  }
  throw new Error('registered Advisor tool was not captured',);
}

/* oxlint-disable typescript/require-await, eslint/require-await -- the runner's hook answers a promise, while this package's check reads the host's recording synchronously. */
/**
 Asserts the built Advisor tool exposes the focused-question parameter.

 The runner hands a plugin's own checks to a hook typed to answer a promise, and
 this check reads the recording the host already made, so it awaits nothing.

 @param host - fake host the built extension registered against

 @throws when the Advisor tool is missing or its schema declares no question parameter
 */
async function assertAdvisorQuestionParameter(
  { host }: { readonly host: FakeExtensionHost },
): Promise<void> {
  /**
   Advisor tool the host recorded.
   */
  const tool = advisorToolOrThrow(host.tools(),);
  if (!schemaDeclaresParameter({
    tool,
    parameterName: QUESTION_PARAMETER_NAME,
  },))
    throw new Error('registered Advisor tool is missing question parameter',);
}
/* oxlint-enable typescript/require-await, eslint/require-await */

//endregion Reading the parameter schema

//region Verification

/**
 Verifies the built extension registers what Pi expects and exposes its question
 parameter.

 @returns the line the verification printed, naming every registration

 @throws when the built module is not an extension, when a registration is missing,
 or when the Advisor tool's schema declares no question parameter; a registration
 the list does not name is refused by this package's `extension.unit.test.ts`,
 not here

 @example
 ```typescript
 await verifyExtension();
 ```
 */
async function verifyExtension(): Promise<string> {
  /**
   What the verification proved.
   */
  const { message, } = await verifyBuiltExtension({
    subject: 'Advisor extension',
    builtExtensionUrl: BUILT_EXTENSION_URL,
    expectedRegistrations: EXPECTED_REGISTRATIONS,
    // The list names every registration the built extension makes,
    // `event:tool_result` and `event:session_shutdown` included, so a name this
    // list loses fails the task. A registration the list does not name is
    // allowed here, and this package's `src/extension.unit.test.ts` case
    // "registers tool, command, renderer, and lifecycle hooks" (`:309` to
    // `:317`) is what refuses one: it compares the tools, commands, renderers
    // and events the factory recorded with `toEqual`, so a registration nobody
    // reviewed fails that case.
    unexpectedRegistrations: 'accepted',
    // The fake this file carried set no `HOME` and changed no working folder.
    processState: 'unchanged',
    host: {
      // The fake this file carried answered `'off'` before an extension set a level.
      thinkingLevel: 'off',
    },
    afterRegistration: assertAdvisorQuestionParameter,
  },);

  return message;
}

console.log(await verifyExtension(),);

//endregion Verification

/**
 Verifies built terminal-title extension behavior at the package output boundary.

 The extension half used to fake Pi's extension interface in this file; it now
 calls the shared runner, which records what the built factory registered and
 hands back the host it registered against. The title half keeps this package's
 own shape: a context that captures every title the extension writes, and the two
 tool lifecycle events whose titles must carry the command.

 The point this file's own fake answered before 2026-12-01 stays its answer: the
 first handler registered for an event is the one it drives.

 @module
 */

import {
  verifyBuiltExtension,
  type FakeExtensionHostOptions,
  type RegistrationOutcome,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';

//region Constants

/**
 What the built extension is, named by the answer and by every failure.
 */
const SUBJECT = 'terminal-title extension';

/**
 URL of the built file Pi loads, as this package's own build wrote it.
 */
const BUILT_EXTENSION_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/**
 Tool-start event name used by Pi extension hooks.
 */
const TOOL_START_EVENT = 'tool_execution_start';

/**
 Tool-end event name used by Pi extension hooks.
 */
const TOOL_END_EVENT = 'tool_execution_end';

/**
 Registrations this verification requires, in the names a verification compares:
 every registration the built extension makes, in the order it makes them.
 */
const EXPECTED_REGISTRATIONS = [
  `event:${TOOL_START_EVENT}`,
  `event:${TOOL_END_EVENT}`,
  'event:session_start',
  'event:session_shutdown',
  'event:agent_end',
  'event:before_agent_start',
] as const;

/**
 Tool call id shared between start and end events in this verification.
 */
const TOOL_CALL_ID = 'verify-call-1';

/**
 Command whose details must survive into the completion title.
 */
const VERIFY_COMMAND = 'ls -l';

/**
 Expected terminal title after command completion.
 */
const EXPECTED_TITLE = 'π Ran ls -l';

/**
 What the fake host is told about points no shared behaviour decides.

 This file's fake answered the thinking level with `'off'`, and this
 verification reads no thinking level.
 */
const HOST_OPTIONS = {
  thinkingLevel: 'off',
} as const satisfies FakeExtensionHostOptions;

//endregion Constants

//region Types

/**
 Minimal handler signature registered through Pi's extension API.
 */
type HandlerFn = (
  event: unknown,
  ctx: TitleContext,
) => unknown;

/**
 Minimal context shape needed to capture title writes.
 */
type TitleContext = {
  readonly ui: {
    readonly setTitle: (title: string,) => void;
  };
};

/**
 Minimal tool execution start event shape this verification drives.
 */
type ToolExecutionStartEvent = {
  /**
   Stable pi tool call identifier.
   */
  readonly toolCallId: string;

  /**
   pi tool name.
   */
  readonly toolName: string;

  /**
   Raw tool arguments from pi.
   */
  readonly args: unknown;
};

/**
 Minimal tool execution end event shape this verification drives.
 */
type ToolExecutionEndEvent = {
  /**
   Stable pi tool call identifier.
   */
  readonly toolCallId: string;

  /**
   pi tool name.
   */
  readonly toolName: string;
};

//endregion Types

//region Title capture

/**
 Creates title-capturing context for built extension handlers.

 @returns fake context and captured title list

 @example
 ```ts
 const { ctx, titles } = createTitleContext();
 ```
 */
function createTitleContext(): Readonly<{
  ctx: TitleContext;
  titles: string[];
}> {
  /**
   Titles written by the extension under verification.
   */
  const titles: string[] = [];

  return {
    ctx: {
      ui: {
        setTitle(title: string,): void {
          titles.push(title,);
        },
      },
    },
    titles,
  };
}

//endregion Title capture

//region Verification

/**
 Drives the start and end handlers the built extension registered and checks the completion title.

 @param host - the fake host the built factory registered against

 @throws when either handler is missing, or the completion title does not carry the command

 @example
 ```ts
 await assertsTheCompletionTitle({ host, module, registrations: [] });
 ```
 */
async function assertsTheCompletionTitle(
  {
    host,
  }: RegistrationOutcome,
): Promise<void> {
  /**
   Capturing context passed to built extension handlers.
   */
  const {
    ctx,
    titles,
  } = createTitleContext();
  /**
   Built start handler, read the way this file's fake read it.
   */
  const startHandler = host.handlerFor<HandlerFn>({
    event: TOOL_START_EVENT,
  },);
  /**
   Built end handler, read the way this file's fake read it.
   */
  const endHandler = host.handlerFor<HandlerFn>({
    event: TOOL_END_EVENT,
  },);

  await startHandler(
    {
      toolCallId: TOOL_CALL_ID,
      toolName: 'bash',
      args: {
        command: VERIFY_COMMAND,
      },
    } satisfies ToolExecutionStartEvent,
    ctx,
  );
  await endHandler(
    {
      toolCallId: TOOL_CALL_ID,
      toolName: 'bash',
    } satisfies ToolExecutionEndEvent,
    ctx,
  );

  /**
   Completion title emitted by the built extension.
   */
  const actualTitle = titles.at(-1,);
  if (actualTitle !== EXPECTED_TITLE) {
    throw new Error(
      `expected completion title ${EXPECTED_TITLE}, got ${actualTitle ?? '<none>'}`,
    );
  }
}

/**
 Verifies built extension preserves command details from start to end titles.

 @returns verification result text naming the registrations and the title this package checks

 @throws when the built module is not an extension, a registration is missing,
 the extension registers one the list does not name, or the title is wrong

 @example
 ```ts
 console.log(await verifyExtension());
 ```
 */
async function verifyExtension(): Promise<string> {
  /**
   What the runner proved about the built factory.
   */
  const { message, } = await verifyBuiltExtension({
    subject: SUBJECT,
    builtExtensionUrl: BUILT_EXTENSION_URL,
    expectedRegistrations: EXPECTED_REGISTRATIONS,
    // The list names every registration the built extension makes, so a name
    // nobody reviewed and a second handler on a listed event are both refused.
    unexpectedRegistrations: 'refused',
    // This verification sets no `HOME` and changes no working folder.
    processState: 'unchanged',
    host: HOST_OPTIONS,
    afterRegistration: assertsTheCompletionTitle,
  },);

  return `${message}; completed bash title ${EXPECTED_TITLE}`;
}

//endregion Verification

console.log(await verifyExtension(),);

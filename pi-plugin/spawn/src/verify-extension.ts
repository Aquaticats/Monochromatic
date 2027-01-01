/**
 Verifies the built spawn-pi extension and its two command-line artifacts.

 The extension half used to fake Pi's extension interface in this file; it now
 calls the shared runner, which records what the built factory registered, and
 drives the two lifecycle handlers the extension captured, the way the extension
 meets them in a session.

 The point this package's own fake answered before 2026-12-01 stays its answer:
 a thinking level of `'off'`.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  access,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { promisify, } from 'node:util';

import type {
  ExtensionHandler,
  SessionShutdownEvent,
  SessionStartEvent,
} from '@earendil-works/pi-coding-agent';
import {
  verifyBuiltExtension,
  type FakeExtensionHost,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';

import {
  createExtensionContext,
  createSessionShutdownEvent,
  createSessionStartEvent,
  type NotificationRecord,
} from './test-fixtures.ts';
import {
  envVar,
  tempDir,
} from './test-support.ts';

//region Constants

/**
 URL of the built file Pi loads, as this package's own build wrote it.
 */
const BUILT_EXTENSION_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/**
 Built CLI path exposed by this package's bin.
 */
const BUILT_CLI_PATH = '../dist/final/node/cli.mjs';

/**
 Source CLI path used by local development mode.
 */
const SOURCE_CLI_PATH = './cli.ts';

/**
 Node executable name used for the source TypeScript CLI check.
 */
const NODE_EXECUTABLE = 'node';

/**
 Expected Node shebang for the built CLI artifact.
 */
const EXPECTED_NODE_SHEBANG = '#!/usr/bin/env node';

/**
 Registrations the built extension must make, in the names a verification compares.
 */
const EXPECTED_REGISTRATIONS = [
  'event:session_start',
  'event:session_shutdown',
  'event:agent_end',
] as const;

//endregion Constants

//region Subprocess helpers

/* oxlint-disable typescript/strict-void-return -- node:util.promisify intentionally accepts execFile even though execFile also returns a ChildProcess handle; this wrapper only consumes the promise result. */
/**
 Promise-returning `execFile` used for inert CLI help checks.
 */
const execFileAsync = promisify(execFile,);
/* oxlint-enable typescript/strict-void-return */

/**
 Runs an inert CLI help invocation and throws with captured detail when it exits non-zero.

 @param command - executable to invoke.

 @param args - CLI arguments, expected to include an inert `--help`.

 @param label - description used in failure message.

 @throws when invocation exits non-zero or fails to spawn.

 @mutates args - `execFileAsync` may inspect or retain argument storage across native process launch.

 @example
 ```typescript
 await runHelpOrThrowAsync({ command: '/pkg/cli.mjs', args: ['--help'], label: 'spawn-pi --help' });
 ```
 */
async function runHelpOrThrowAsync(
  {
    command,
    args,
    label,
  }: {
    readonly command: string;
    args: string[];
    readonly label: string;
  },
): Promise<void> {
  try {
    await execFileAsync(
      command,
      args,
      { encoding: 'utf8', },
    );
  }
  catch (error: unknown) {
    throw new Error(
      `${label} failed: ${String(error,)}`,
      { cause: error, },
    );
  }
}

//endregion Subprocess helpers

//region The extension half

/**
 Drive the lifecycle handlers the stand-in host captured.

 @param host - stand-in host whose handlers are driven
 */
async function drivesTheHandlers({ host, }: {
  readonly host: FakeExtensionHost;
},): Promise<void> {
  await driveLifecycleHandlers({ host, },);
}

/**
 Drives the two lifecycle handlers the built extension registered.

 The session-start handler starts this session's state; the shutdown handler stops
 the completion monitor. Both handlers are read the way this package's own fake
 read them, taking the first registered for an event.

 @param host - the fake host the built extension registered against

 @throws when a handler is missing or does not answer

 @example
 ```typescript
 await driveLifecycleHandlers({ host });
 ```
 */
async function driveLifecycleHandlers(
  {
    host,
  }: {
    readonly host: FakeExtensionHost;
  },
): Promise<void> {
  /**
   Temporary Pi agent directory the handlers write their state under.
   */
  await using dir = await tempDir({ prefix: 'spawn-pi-verify-', },);
  /**
   Temporary home the handlers and warning check stay isolated in.
   */
  await using homeDir = await tempDir({ prefix: 'spawn-pi-verify-home-', },);
  /**
   Environment override routing the extension's state into that directory.
   */
  using _agentDir = envVar({
    name: 'PI_CODING_AGENT_DIR',
    value: dir.path,
  },);
  /**
   Environment override keeping the verification out of the real home.
   */
  using _home = envVar({
    name: 'HOME',
    value: homeDir.path,
  },);
  /**
   PATH without a spawn-pi command so the built extension must warn.
   */
  using _path = envVar({
    name: 'PATH',
    value: '/usr/bin:/bin',
  },);
  /**
   User-local bin directory holding a conflicting personal spawn-pi file.
   */
  const localBin = join(
    homeDir.path,
    '.local',
    'bin',
  );
  await mkdir(
    localBin,
    { recursive: true, },
  );
  /**
   Conflicting file at the retired home link path.
   */
  const conflictingPath = join(
    localBin,
    'spawn-pi',
  );
  await writeFile(
    conflictingPath,
    'existing spawn-pi\n',
  );
  /**
   Notifications captured from the interactive fake UI.
   */
  const notifications: NotificationRecord[] = [];

  /**
   The extension's session-start handler.
   */
  const sessionStart = host.handlerFor<ExtensionHandler<SessionStartEvent>>({
    event: 'session_start',
  },);
  /**
   The extension's session-shutdown handler.
   */
  const sessionShutdown = host.handlerFor<ExtensionHandler<SessionShutdownEvent>>({
    event: 'session_shutdown',
  },);

  await sessionStart(
    createSessionStartEvent(),
    createExtensionContext({
      sessionId: 'verify-session',
      sessionFile: join(
        dir.path,
        'verify.jsonl',
      ),
      cwd: dir.path,
      hasUI: true,
      notifications,
    },),
  );
  if (notifications.length !== 1)
    throw new Error(`spawn-pi missing-command warning count was ${String(notifications.length,)}`,);
  /**
   Warning notification the missing command must produce.
   */
  const [warning,] = notifications;
  if (warning === undefined)
    throw new Error('spawn-pi missing-command warning was not surfaced',);
  if (warning.level !== 'warning')
    throw new Error(`spawn-pi missing-command warning level was ${warning.level}`,);
  /**
   Whether the warning carries the spawn-pi public warning prefix.
   */
  const warningHasTag = warning
    .message
    .includes('[spawn-pi]',);
  if (!warningHasTag)
    throw new Error(`spawn-pi missing-command warning text was ${warning.message}`,);
  /**
   Conflicting file text after the built extension ran.
   */
  const conflictingText = await readFile(
    conflictingPath,
    'utf8',
  );
  if (conflictingText !== 'existing spawn-pi\n')
    throw new Error('spawn-pi built extension changed the conflicting home file',);
  await sessionShutdown(
    createSessionShutdownEvent(),
    createExtensionContext({ sessionId: 'verify-session', },),
  );
}

/**
 Verifies the built extension registers the events Pi expects and starts cleanly.

 @returns what the verification proved, naming every registration

 @throws when the built module is not an extension, when a registration is
 missing, when the extension registers one the list does not name, or when a
 lifecycle handler fails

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
    subject: 'spawn-pi extension',
    builtExtensionUrl: BUILT_EXTENSION_URL,
    expectedRegistrations: EXPECTED_REGISTRATIONS,
    // The list names every registration the built extension makes, so a name
    // nobody reviewed and a second handler on a listed event are both refused.
    unexpectedRegistrations: 'refused',
    // This package's fake set no `HOME` and changed no working folder; the state
    // it does change, `PI_CODING_AGENT_DIR`, is its own disposable below.
    processState: 'unchanged',
    host: {
      thinkingLevel: 'off',
    },
    afterRegistration: drivesTheHandlers,
  },);

  return message;
}

//endregion The extension half

//region The command-line artifacts

/**
 Verifies the built CLI exists, carries the Node shebang, and prints help without
 opening a terminal.

 @throws when the artifact is missing or its help invocation fails

 @example
 ```typescript
 await verifyBuiltCli();
 ```
 */
async function verifyBuiltCli(): Promise<void> {
  /**
   Absolute path of the built CLI.
   */
  const builtCliPath = fileURLToPath(new URL(
    BUILT_CLI_PATH,
    import.meta.url,
  ),);

  try {
    await access(builtCliPath,);
  }
  catch (error: unknown) {
    throw new Error(
      `missing built spawn-pi CLI: ${builtCliPath}`,
      { cause: error, },
    );
  }

  /**
   Source text of the built CLI, for the shebang check.
   */
  const builtCliText = await readFile(
    builtCliPath,
    'utf8',
  );
  if (!builtCliText.startsWith(EXPECTED_NODE_SHEBANG,))
    throw new Error('built spawn-pi CLI does not use the Node shebang',);

  await runHelpOrThrowAsync({
    command: builtCliPath,
    args: ['--help',],
    label: 'built spawn-pi --help',
  },);
}

/**
 Verifies the source CLI can be evaluated by Node in local development mode
 without opening a terminal.

 @throws when the source help invocation fails

 @example
 ```typescript
 await verifySourceCli();
 ```
 */
async function verifySourceCli(): Promise<void> {
  /**
   Absolute path of the source CLI.
   */
  const sourceCliPath = fileURLToPath(new URL(
    SOURCE_CLI_PATH,
    import.meta.url,
  ),);

  await runHelpOrThrowAsync({
    command: NODE_EXECUTABLE,
    args: [
      sourceCliPath,
      '--help',
    ],
    label: 'source spawn-pi --help under Node',
  },);
}

//endregion The command-line artifacts

/**
 Runs every check this package's verification makes and prints what it proved.

 @throws when the extension or either command-line artifact is wrong

 @example
 ```sh
 pants --no-pantsd export-codegen //package/pi-plugin/spawn:verify.extension
 ```
 */
/**
 What the extension half proved.
 */
const extensionMessage = await verifyExtension();
await verifyBuiltCli();
await verifySourceCli();

console.log(
  `spawn-pi verified: ${extensionMessage}; Node CLI artifact; source CLI help; inert built CLI help`,
);

#!/usr/bin/env node
/**
 Loads the built package the way Pi does, lets one agent settle, quits the way Pi does, and ends at once.

 A program of its own, so that a test can give it a bus and home folders that are not the person's: the
 notification library reads both from the environment of the process that posts.

 Words: the folder the agent worked in, an empty folder for Pi's agent directory, and `without-quitting` to end
 without Pi's quit event. It prints one line of JSON, the milliseconds the quit took.

 @module
 */

import { join, } from 'node:path';

import {
  createEventBus,
  discoverAndLoadExtensions,
} from '@earendil-works/pi-coding-agent';

import {
  createAgentSettledEvent,
  createExtensionContext,
  createSessionShutdownEvent,
} from './test-fixtures.ts';

/**
 This package's folder, which Pi reads the extension from.
 */
const PACKAGE_FOLDER = join(
  import.meta.dirname,
  '..',
);

/**
 What the caller asked for.
 */
const [folder = '', agentDirectory = '', ending = 'quitting',] = process.argv
  .slice(2,);

/**
 What Pi's discovery found in this package.
 */
const {
  extensions,
  errors,
} = await discoverAndLoadExtensions(
  [PACKAGE_FOLDER,],
  agentDirectory,
  agentDirectory,
  createEventBus(),
);
if (errors.length > 0)
  throw new Error(`Pi discovery reported: ${JSON.stringify(errors,)}`,);

/**
 The one extension the package holds.
 */
const [extension,] = extensions;
if ((extension === undefined) || (extensions.length !== 1))
  throw new Error(`expected one extension, received ${String(extensions.length,)}`,);

/**
 The one settlement handler the extension registered.
 */
const [settle,] = extension.handlers
  .get('agent_settled',)
  ?? [];
/**
 The one handler of the end of a session.
 */
const [shutDown,] = extension.handlers
  .get('session_shutdown',)
  ?? [];
if ((settle === undefined) || (shutDown === undefined))
  throw new Error('the extension registered no settlement handler or no session shutdown handler',);

/**
 Context Pi passes with each event.
 */
const context = createExtensionContext({ cwd: folder, },);
/**
 What the settlement handler gave Pi, which is nothing to wait for.
 */
const hookResult = settle(
  createAgentSettledEvent({ aborted: false, },),
  context,
);
if (hookResult !== undefined)
  throw new Error('the settlement handler made Pi wait for the desktop',);

if (ending === 'without-quitting')
  process.exit(0,);

/**
 When Pi began to quit.
 */
const started = performance.now();
// Pi awaits this event and then ends its process.
await shutDown(
  createSessionShutdownEvent({ reason: 'quit', },),
  context,
);
/**
 Ends the process at once, as Pi does once the quit event has returned.
 */
function endAtOnce(): void {
  process.exit(0,);
}

/**
 Prints how long the quit took, then ends.
 */
function reportAndEnd(): void {
  process.stdout
    .write(
    `${JSON.stringify({ quitMs: performance.now() - started, },)}\n`,
    endAtOnce,
    );
}

// The empty write ends once what the extension logged is out, so that ending at once cuts no line off.
process.stderr
  .write(
  '',
  reportAndEnd,
  );

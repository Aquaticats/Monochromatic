/**
 Exercises built goal package through real Pi discovery and runtime boundaries.
 
 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import { verifyDefaultCompletionExhaustion, } from './pi-runtime-verifier-completion.ts';
import { verifyGoalEventValidation, } from './pi-runtime-verifier-event-validation.ts';
import { verifyDiscoveredGoalFlow, } from './pi-runtime-verifier-goal-flow.ts';
import { verifyInjectedReviewerOutcomes, } from './pi-runtime-verifier-review.ts';
import { verifyOrdinaryToolsAfterAbort, } from './pi-runtime-verifier-tools.ts';

//region Verification

/**
 Run all disposable Pi consumer-boundary checks.
 
 @returns verification result text
 
 @example
 ```ts
 console.log(await verifyPiGoalRuntime());
 ```
 */
async function verifyPiGoalRuntime(): Promise<string> {
  /**
   Disposable root removed after every success or failure path.
   */
  await using temporary = await usingTempDirectory({ prefix: 'pi-goal-runtime-', },);
  /**
   Disposable Pi global directory.
   */
  const agentDirectory = join(
    temporary.path,
    'agent',
  );
  /**
   Disposable persisted session directory.
   */
  const sessionDirectory = join(
    temporary.path,
    'sessions',
  );
  /**
   Disposable ordinary-tool workspace.
   */
  const workspaceDirectory = join(
    temporary.path,
    'workspace',
  );
  await Promise.all([
    mkdir(
      agentDirectory,
      { recursive: true, },
    ),
    mkdir(
      sessionDirectory,
      { recursive: true, },
    ),
    mkdir(
      workspaceDirectory,
      { recursive: true, },
    ),
  ],);
  await writeFile(
    join(
      agentDirectory,
      'settings.json',
    ),
    '{}\n',
  );
  /**
   Goal package directory is task working directory.
   */
  const packageDirectory = process.cwd();
  /**
   Real-loader lifecycle flow and active harness for completion.
   */
  const flow = await verifyDiscoveredGoalFlow({
    packageDirectory,
    agentDirectory,
    sessionDirectory,
  },);
  /**
   Canonical private-event validation regression result.
   */
  const eventValidation = verifyGoalEventValidation();
  /**
   Default registered noninteractive exhaustion result.
   */
  const exhaustion = await verifyDefaultCompletionExhaustion(flow.harness,);
  /**
   Deterministic injected reviewer denial and approval results.
   */
  const reviews = await verifyInjectedReviewerOutcomes();
  /**
   Real AgentSession ordinary-tool names executed after abort boundary.
   */
  const tools = await verifyOrdinaryToolsAfterAbort({
    packageDirectory,
    agentDirectory,
    workspaceDirectory,
    sessionDirectory: join(
      temporary.path,
      'tool-sessions',
    ),
  },);
  return `pi-goal Pi runtime verified: ${flow.summary}; ${eventValidation}; ${exhaustion}; ${reviews}; tools ${tools.join(', ')}`;
}

//endregion Verification

console.log(await verifyPiGoalRuntime(),);

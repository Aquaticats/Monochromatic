/**
 Exercises the built pi guardrail package through a real Pi session in a throwaway repository.
 
 The session runs Pi's own agent loop and Bash tool against the built extension,
 so a denied Bash call is denied where a model would reach it,
 and the refusal names the command to run instead.
 The editor arm runs in the same shape and asks for an editor whose call would never end.
 The last arm runs a heavy call on a loaded stand-in computer and reads the note in its result.
 
 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { resolveRealGit, } from '@monochromatic-dev/git-executable-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  callSentence,
  verifyLiteralRmGuardAtPiBoundary,
  type LiteralRmSessionOutcome,
} from './pi-runtime-verifier-literal-rm.ts';
import {
  type EditorSessionOutcome,
  verifyEditorRefusalAtPiBoundary,
} from './pi-runtime-verifier-editor.ts';
import {
  type HeavyWorkSessionOutcome,
  verifyHeavyWorkNoteAtPiBoundary,
} from './pi-runtime-verifier-heavy-work.ts';
import {
  createThrowawayRepository,
  type ThrowawayRepository,
} from './pi-runtime-verifier-repository.ts';
import { verifyAbsoluteGitGuardAtPiBoundary, } from './pi-runtime-verifier-session.ts';

//region Types

/**
 Disposable directory owner removed through `await using`.
 */
type AsyncTemporaryDirectory = {
  /**
   Directory root every verification resource lives in.
   */
  readonly path: string;
  /**
   Removes the directory and everything below it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

//endregion Types

//region Scratch

/**
 Creates a disposable directory below the configured scratch root.
 
 @returns asynchronous temporary directory owner
 
 @example
 ```typescript
 await using temporary = await createTemporaryDirectory();
 ```
 */
async function createTemporaryDirectory(): Promise<AsyncTemporaryDirectory> {
  /**
   Unique root containing every verifier-controlled resource.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'pi-guardrail-runtime-',
  ),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

//endregion Scratch

//region Verification

/**
 Runs the real-session verification of the absolute real-Git path guard.
 
 The Pi global directory is disposable and holds empty settings,
 so this host's own extension configuration takes no part.
 
 @param packageDirectory - built package directory whose manifest names its extension
 
 @param temporaryRoot - disposable directory for every resource
 
 @returns the verified outcome summary
 
 @throws when Pi reports extension errors or its answers differ from the guardrail's contract
 
 @example
 ```typescript
 await verifyPiGuardrailRuntime({ packageDirectory: process.cwd(), temporaryRoot: temporary.path });
 ```
 */
async function verifyPiGuardrailRuntime({
  packageDirectory,
  temporaryRoot,
}: {
  readonly packageDirectory: string;
  readonly temporaryRoot: string;
},): Promise<string> {
  /**
   Disposable Pi global directory.
   */
  const agentDirectory = join(
    temporaryRoot,
    'agent',
  );
  /**
   Disposable persisted session directory.
   */
  const sessionDirectory = join(
    temporaryRoot,
    'sessions',
  );
  /**
   Throwaway repository the session works in.
   */
  const repositoryRoot = join(
    temporaryRoot,
    'repository',
  );
  await mkdir(
    agentDirectory,
    { recursive: true, },
  );
  await mkdir(
    sessionDirectory,
    { recursive: true, },
  );
  await writeFile(
    join(
      agentDirectory,
      'settings.json',
    ),
    '{}\n',
  );
  /**
   Repository with one staged file and no commit yet.
   */
  const repository: ThrowawayRepository = await createThrowawayRepository({ root: repositoryRoot, },);
  /**
   Real Git binary of this host, spelled the way a model spells it.
   */
  const realGitPath = await resolveRealGit();
  /**
   What the real Git session showed.
   */
  const gitOutcome = await verifyAbsoluteGitGuardAtPiBoundary({
    packageDirectory,
    agentDirectory,
    sessionDirectory,
    repository,
    realGitPath,
  },);
  /**
   Workspace the literal-path session writes its scripts in.
   */
  const literalWorkspace = join(
    temporaryRoot,
    'literal-rm-workspace',
  );
  await mkdir(
    literalWorkspace,
    { recursive: true, },
  );
  /**
   What the literal-path session showed, and the tool calls it dispatched.
   */
  const literalOutcome: LiteralRmSessionOutcome = await verifyLiteralRmGuardAtPiBoundary({
    packageDirectory,
    agentDirectory,
    sessionDirectory,
    workspaceRoot: literalWorkspace,
  },);
  /**
   Workspace the editor refusal's session runs its one call in.
   */
  const editorWorkspace = join(
    temporaryRoot,
    'editor-workspace',
  );
  await mkdir(
    editorWorkspace,
    { recursive: true, },
  );
  /**
   What the editor session showed.
   */
  const editorOutcome: EditorSessionOutcome = await verifyEditorRefusalAtPiBoundary({
    packageDirectory,
    agentDirectory,
    sessionDirectory,
    workspaceRoot: editorWorkspace,
  },);
  /**
   Checkout the heavy call of the note's session runs in.
   */
  const heavyWorkspace = join(
    temporaryRoot,
    'heavy-work-workspace',
  );
  await mkdir(
    heavyWorkspace,
    { recursive: true, },
  );
  /**
   What the note's session showed. It runs last, as it replaces file reads with a loaded stand-in computer's.
   */
  const heavyOutcome: HeavyWorkSessionOutcome = await verifyHeavyWorkNoteAtPiBoundary({
    packageDirectory,
    agentDirectory,
    sessionDirectory,
    workspaceRoot: heavyWorkspace,
  },);
  return [
    gitOutcome.summary,
    literalOutcome.summary,
    editorOutcome.summary,
    heavyOutcome.summary,
    `tool calls Pi dispatched: ${literalOutcome.recordedCalls
      .map(function callSentenceOf(call) {
        return callSentence(call,);
      },)
      .join('; ',)}`,
  ].join('\n',);
}

//endregion Verification

/**
 Disposable root removed after every outcome.
 */
await using temporary = await createTemporaryDirectory();

console.log(await verifyPiGuardrailRuntime({
  packageDirectory: process.cwd(),
  temporaryRoot: temporary.path,
},),);

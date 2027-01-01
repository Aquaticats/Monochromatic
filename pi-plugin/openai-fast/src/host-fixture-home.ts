/**
 Disposable workspace and agent storage isolated from every real pi home.
 
 @module
 */
import { mkdir, } from 'node:fs/promises';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

//region Workspace ownership: remove only test-created storage.

/**
 Paths and cleanup authority for one independently owned fixture home.
 */
export type FixtureHome = {
  /**
   Root containing only files created by this fixture.
   */
  readonly root: string;
  /**
   Synthetic project directory given to createAgentSession.
   */
  readonly cwd: string;
  /**
   Disposable agent configuration directory, never the actual pi home.
   */
  readonly agentDir: string;
  /**
   Optional synthetic models.json consumed by the real host.
   */
  readonly modelsPath: string;
  /**
   Disposable cached catalog used to test cached-only discovery.
   */
  readonly modelsStorePath: string;
  /**
   Session persistence directory for real resume and branch tests.
   */
  readonly sessionDir: string;

  /**
   Delete only this fixture's temporary root after dependent sessions close.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Create independent workspace, config, cache, and session storage paths.
 
 @returns asynchronously disposable home for native-host scenarios
 
 @example
 ```ts
 await using home = await fixtureHome();
 ```
 */
export async function fixtureHome(): Promise<FixtureHome> {
  /**
   Newly created storage is owned immediately, even if initialization fails.
   */
  const directory = await usingTempDirectory({ prefix: 'openai-fast-host-', },);
  /**
   Root directory of the fixture home.
   */
  const { path: root, } = directory;
  /**
   Every derived storage path remains inside the owned temporary root.
   */
  const agentDir = join(
    root,
    'agent',
  );
  /**
   Synthetic project directory given to createAgentSession.
   */
  const cwd = join(
    root,
    'workspace',
  );
  /**
   Owned disposables, transferred to the returned home once initialization
   succeeds.
   */
  await using cleanup = new AsyncDisposableStack();
  cleanup.use(directory,);
  await Promise.all([
    mkdir(cwd,),
    mkdir(agentDir,),
  ],);
  /**
   Ownership transferred from the setup scope.
   */
  const owned = cleanup.move();
  /**
   Frozen resource retains cleanup authority without mutable path fields.
   */
  return Object.freeze({
    root,
    cwd,
    agentDir,
    modelsPath: join(
      agentDir,
      'models.json',
    ),
    modelsStorePath: join(
      agentDir,
      'models-store.json',
    ),
    sessionDir: join(
      agentDir,
      'sessions',
    ),
    async [Symbol.asyncDispose](): Promise<void> {
      await owned.disposeAsync();
    },
  },);
}

//endregion Workspace ownership

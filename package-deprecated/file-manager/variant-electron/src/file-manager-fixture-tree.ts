/**
 Throwaway fixture directory tree the Electron file manager boundary tests browse.
 
 The tree is created under the run's throwaway fixture home folder, so the
 tests read and change nothing of the account's own files.
 
 @example
 ```ts
 const fixture = await createFixtureTree({ parentPath });
 ```
 
 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 Fixture directory tree of known contents the app browses during a test.
 
 @example
 ```ts
 const fixture = await createFixtureTree({ parentPath: '/tmp/x/home' });
 ```
 */
export type FixtureTree = {
  /**
   Path of the `alpha` subdirectory (first entry, dirs sort first).
   */
  readonly alphaPath: string;

  /**
   Path of the `beta` subdirectory (second entry).
   */
  readonly betaPath: string;

  /**
   Fixture root the first pane lists.
   */
  readonly rootPath: string;
};

/**
 Creates the throwaway fixture tree inside the run's own fixture place:
 `alpha/` (with one nested directory and one file), `beta/` (empty), and one
 root-level file, so the sorted root listing is deterministic: alpha, beta,
 readme.txt.
 
 @param parentPath - throwaway home folder of the run, removed with its fixture scope.
 
 @returns Fixture paths.
 
 @example
 ```ts
 const fixture = await createFixtureTree({ parentPath });
 ```
 */
export async function createFixtureTree({ parentPath, }: { readonly parentPath: string; },): Promise<FixtureTree> {
  /**
   Fixture folder name inside the run's throwaway place.
   */
  const fixtureDirectoryName = 'file-manager-fixture';
  /**
   Absolute path of the fixture root.
   */
  const rootPath = join(
    parentPath,
    fixtureDirectoryName,
  );

  /**
   First subdirectory, aligned to the root's row when descended into.
   */
  const alphaPath = join(
    rootPath,
    'alpha',
  );

  /**
   Second subdirectory, stacked one row below when descended into.
   */
  const betaPath = join(
    rootPath,
    'beta',
  );

  await mkdir(
    join(
      alphaPath,
      'nested-one',
    ),
    { recursive: true, },
  );
  await mkdir(
    betaPath,
    { recursive: true, },
  );
  await writeFile(
    join(
      alphaPath,
      'note.txt',
    ),
    'fixture note\n',
    'utf8',
  );
  await writeFile(
    join(
      rootPath,
      'readme.txt',
    ),
    'fixture readme\n',
    'utf8',
  );

  return {
    alphaPath,
    betaPath,
    rootPath,
  };
}

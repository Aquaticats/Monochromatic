/**
 Writing and checking the generated Pants BUILD files.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-function-root-let -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-returns-check -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-duplicate-imports -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */

import {
  existsSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import {
  generateRepository,
} from './repository.ts';
import {
  buildSandboxManifest,
} from './sandbox.ts';
import type {
  Generation,
} from './repository.ts';

//region Write and check

/**
 Write every generated BUILD file under a repository root.

 @param rootDir - repository root

 @returns generation summary

 @example
 ```ts
 writeBuilds({ rootDir: '/repo', },);
 ```
 */
export function writeBuilds({
  rootDir,
  packagePath = null,
}: {
  readonly rootDir: string;
  readonly packagePath?: string | null;
},): Generation {
  /**
   Generation value computed for this task.
   */
  const generation = generateRepository(rootDir,);
  /**
   RepoRoot value computed for this task.
   */
  const repoRoot = resolve(rootDir,);
  for (const [relativePath, text] of generation.files) {
    if ((packagePath !== null) && (relativePath !== 'BUILD')
      && (relativePath !== `${packagePath}/BUILD`)) {
      continue;
    }
    /**
     AbsolutePath value computed for this task.
     */
    const absolutePath = join(
      repoRoot,
      relativePath,
    );
    mkdirSync(
      dirname(absolutePath,),
      { recursive: true, },
    );
    writeFileSync(
      absolutePath,
      text,
    );
  }
  /**
   Manifest value computed for this task.
   */
  const manifest = buildSandboxManifest(repoRoot,);
  if (manifest !== null) {
    writeFileSync(
      join(
        repoRoot,
        'sandbox-deps.json',
      ),
      `${JSON.stringify(
        manifest,
        undefined,
        2,
      )}
`,
    );
  }
  return generation;
}

/**
 Compare every generated BUILD file with what stands on disk.

 @param rootDir - repository root

 @returns checked paths and differing paths

 @example
 ```ts
 checkBuilds({ rootDir: '/repo', },).differences;
 ```
 */
export function checkBuilds({
  rootDir,
  packagePath = null,
}: {
  readonly rootDir: string;
  readonly packagePath?: string | null;
},): {
  readonly generation: Generation;
  readonly checked: number;
  readonly differences: readonly string[];
} {
  /**
   Generation value computed for this task.
   */
  const generation = generateRepository(rootDir,);
  /**
   RepoRoot value computed for this task.
   */
  const repoRoot = resolve(rootDir,);
  /**
   Differences value computed for this task.
   */
  const differences: string[] = [];
  /**
   Checked value computed for this task.
   */
  let checked = 0;
  for (const [relativePath, text] of generation.files) {
    if ((packagePath !== null) && (relativePath !== 'BUILD')
      && (relativePath !== `${packagePath}/BUILD`)) {
      continue;
    }
    checked += 1;
    /**
     AbsolutePath value computed for this task.
     */
    const absolutePath = join(
      repoRoot,
      relativePath,
    );
    if (!existsSync(absolutePath,)) {
      differences.push(`missing: ${relativePath}`,);
      continue;
    }
    if (readFileSync(
      absolutePath,
      'utf8',
    ) !== text) {
      differences.push(`differs: ${relativePath}`,);
    }
  }
  return {
    generation,
    checked,
    differences,
  };
}

/**
 Print notices to standard error, one per line.

 @param notices - notices to print

 @returns nothing
 */
export function printNotices(notices: readonly string[],): void {
  for (const notice of notices) {
    console.error(notice,);
  }
}

//endregion Write and check

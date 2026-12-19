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
 Serialize `sandbox-deps.json` for one repository checkout.

 @param rootDir - repository root

 @returns manifest text, or null when the checkout has no lockfile or node_modules
 */
function sandboxDepsText(rootDir: string,): string | null {
  /**
   Manifest value computed for this task.
   */
  const manifest = buildSandboxManifest(resolve(rootDir,),);
  if (manifest === null) {
    return null;
  }
  return `${JSON.stringify(
    manifest,
    undefined,
    2,
  )}
`;
}

/**
 Write `sandbox-deps.json` without writing any BUILD file.

 @param rootDir - repository root

 @returns true when a manifest was written

 @example
 ```ts
 writeSandboxDeps('/repo');
 ```
 */
export function writeSandboxDeps(rootDir: string,): boolean {
  /**
   Manifest text computed for this task.
   */
  const text = sandboxDepsText(rootDir,);
  if (text === null) {
    return false;
  }
  writeFileSync(
    join(
      resolve(rootDir,),
      'sandbox-deps.json',
    ),
    text,
  );
  return true;
}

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
  rootOnly = false,
  rootBuildOnly = false,
}: {
  readonly rootDir: string;
  readonly packagePath?: string | null;
  readonly rootOnly?: boolean;
  readonly rootBuildOnly?: boolean;
},): Generation {
  /**
   Generation value computed for this task.
   */
  const generation = generateRepository(rootDir,);
  /**
   RepoRoot value computed for this task.
   */
  const repoRoot = resolve(rootDir,);
  /**
   Whether only the root BUILD file is written.
   */
  const writesOnlyRootBuild = rootOnly || rootBuildOnly;
  for (const [relativePath, text] of generation.files) {
    if (writesOnlyRootBuild) {
      if (relativePath !== 'BUILD') {
        continue;
      }
    }
    else if ((packagePath !== null) && (relativePath !== 'BUILD')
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
  if (!rootBuildOnly) {
    writeSandboxDeps(repoRoot,);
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
  /**
   Manifest text computed for this task.
   */
  const manifestText = sandboxDepsText(repoRoot,);
  if (manifestText !== null) {
    checked += 1;
    /**
     AbsolutePath value computed for this task.
     */
    const manifestPath = join(
      repoRoot,
      'sandbox-deps.json',
    );
    if (!existsSync(manifestPath,)) {
      differences.push('missing: sandbox-deps.json',);
    }
    else if (readFileSync(
      manifestPath,
      'utf8',
    ) !== manifestText) {
      differences.push('differs: sandbox-deps.json',);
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

/**
 Writing and checking `sandbox-deps.json`, the manifest Pants sandboxes read to
 link node_modules.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */

import {
  existsSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import {
  join,
  resolve,
} from 'node:path';

import {
  buildSandboxManifest,
} from './sandbox.ts';

/**
 Serialize `sandbox-deps.json` for one repository checkout.

 @param rootDir - repository root

 @returns manifest text, or null when the checkout has no lockfile
 */
export function sandboxDepsText(rootDir: string,): string | null {
  /**
   Value used by this step.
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
 Write `sandbox-deps.json` from the repository lockfile.

 @param rootDir - repository root

 @returns true when a manifest was written
 */
export function writeSandboxDeps(rootDir: string,): boolean {
  /**
   Value used by this step.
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
 Compare `sandbox-deps.json` with the manifest built from pnpm-lock.yaml.

 @param rootDir - repository root

 @returns whether a manifest was checked and each missing or differing file
 */
export function checkSandboxDeps({
  rootDir,
}: {
  readonly rootDir: string;
},): {
  readonly checked: number;
  readonly differences: readonly string[];
} {
  /**
   Value used by this step.
   */
  const repoRoot = resolve(rootDir,);
  /**
   Value used by this step.
   */
  const manifestText = sandboxDepsText(repoRoot,);
  if (manifestText === null) {
    return {
      checked: 0,
      differences: [],
    };
  }
  /**
   Value used by this step.
   */
  const differences: string[] = [];
  /**
   Value used by this step.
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
  return {
    checked: 1,
    differences,
  };
}

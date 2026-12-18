/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// replaced parents for inspect-language-confinement.
import {
  mkdir,
  mkdtemp,
  realpath,
  symlink
} from 'node:fs/promises';
import { join } from 'node:path';
import { base } from './inspect-language-confinement.fixtures.ts';
import { userRuntimeDirectory } from './inspect-language-confinement.summary-and-verdicts.ts';
import { rustCase } from './inspect-language-confinement.rust-case.ts';
import { checkRust } from './inspect-language-confinement.rust-check.ts';
import { checkTs } from './inspect-language-confinement.typescript-checks.ts';
import { tsCase } from './inspect-language-confinement.ts-case.ts';
/**
 region projects below /tmp and /run: the sandbox replaces both, and the project is bound back read-only.
 Private state lives on the same file system as each project, so hard-link and rename probes are meaningful;
 for /tmp the cache variable reaches it through a symbolic link, which the application resolves first.
 */
export const replacedParents: string[] = [];
// The literal /tmp, not os.tmpdir(), which follows TMPDIR and could point elsewhere.
for (const [location, directory] of [
  [
    'tmp',
    '/tmp'
  ],
  [
    'run',
    userRuntimeDirectory
  ]
] as [
  string,
  string
][]) {
  /**
   The parent value.
   */
  const parent = (await realpath(
    (await mkdtemp(join(
      directory,
      'ide-language-confinement-'
    ))),
  ));
  replacedParents.push(parent);
  /**
   The resolved cache value.
   */
  const resolvedCache = join(
    parent,
    'app-cache'
  );
  (await mkdir(resolvedCache));
  /**
   The cache value.
   */
  let cache = resolvedCache;
  if (location === 'tmp') {
    cache = join(
      base,
      'cache-link-to-tmp'
    );
    (await symlink(
      resolvedCache,
      cache
    ));
  }
  /**
   The where value.
   */
  const where = {
    parent,
    cache
  };
  /**
   The state base value.
   */
  const stateBase = join(
    resolvedCache,
    'monochromatic-ide',
    'language'
  );
  (await checkRust({
    label: `rust-below-${  location}`,
    finished: (await rustCase({
      name: `rust-below-${  location}`,
      unconfined: false,
      where
    })),
    stateBase
  }));
  (await checkTs({
    label: `ts7-below-${  location}`,
    finished: (await tsCase({
      name: `ts7-below-${  location}`,
      unconfined: false,
      where
    })),
    stateBase
  }));
}
// endregion

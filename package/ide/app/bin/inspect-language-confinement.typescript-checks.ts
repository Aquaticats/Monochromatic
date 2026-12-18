// typescript checks for inspect-language-confinement.
import { tsCase } from './inspect-language-confinement.ts-case.ts';
import { join } from 'node:path';
import { randomBytes } from 'node:crypto';
import {
  readdir,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { isEmptyDirectoryDifference } from './home-write-control.ts';
import {
  base,
  makeTypeScript,
  VALUE_8,
  tsIndex,
  VALUE_3_000,
  results
} from './inspect-language-confinement.fixtures.ts';
import {
  snapshot,
  tomlTable,
  sleep,
  treeDiff,
  stateOf,
  probeDocuments,
  marked,
  stateRoot,
  offsetOf
} from './inspect-language-confinement.observation-helpers.ts';
import { run } from './inspect-language-confinement.plan-and-run.ts';
import {
  probeVariables,
  probeVerdicts,
  projectWritesNotReadOnly,
  record,
  allowedMount
} from './inspect-language-confinement.summary-and-verdicts.ts';
import type { CaseRun } from './inspect-language-confinement.rust-case.ts';
/**
 The checkTs function.

 @internal
 */
export async function checkTs({
  label,
  finished: {
    project,
    before,
    after,
    outcome,
    marker
  },
  stateBase = stateRoot
}: {
  readonly label: string;
  readonly finished: CaseRun;
  readonly stateBase?: string
}): Promise< void > {
  /**
   The difference value.
   */
  const difference = treeDiff({
    before,
    after
  });
  /**
   The state value.
   */
  const state = stateOf({
    project,
    server: 'typescript-native',
    root: stateBase
  });
  /**
   The documents value.
   */
  const documents = (await probeDocuments(join(
    state,
    'cache'
  )));
  /**
   The launcher value.
   */
  const launcher = documents.find(function findDocument(document) {
    return document.who === 'ts7-launcher'; 
  });
/**
   The allowlist, the redirects, and PWD, which bubblewrap itself sets to the working directory after
   clearing the environment (measured: `bwrap ... --clearenv -- /usr/bin/env` prints only PWD).
   */
  const allowedNames = new Set([
    'PATH',
    'HOME',
    'USER',
    'LOGNAME',
    'LANG',
    'LC_ALL',
    'LC_CTYPE',
    'LC_MESSAGES',
    'TZ',
    'CARGO_HOME',
    'RUSTUP_HOME',
    'RUSTUP_TOOLCHAIN',
    'XDG_CACHE_HOME',
    'npm_config_cache',
    'PWD'
  ]);
  /**
   The unexpected names value.
   */
  const unexpectedNames = (launcher?.environment ?? []).filter(function filterName(name) {
    return (!allowedNames.has(name)) && (!name.startsWith('IDE_PROBE_'))
      && (name !== 'IDE_LANGUAGE_SESSION');
  });
  /**
   The violations value.
   */
  const violations = probeVerdicts(documents);
  /**
   The not read only value.
   */
  const notReadOnly = projectWritesNotReadOnly(documents);
  /**
   The writable mounts value.
   */
  const writableMounts = launcher?.writableMounts ?? [];
  (await writeFile(
    join(
      results,
      `${label  }.probes.json`
    ),
    JSON.stringify(
      { documents },
      null,
      2
    )
  ));
  (await record({
    name: label,
    checks: [
      [
        'inspection exited cleanly',
        outcome.status === 0
      ],
      [
        'hover succeeded',
        (outcome.result('hover')
          .matched
          === true)
          && outcome.hover('hover')
            .includes('greet')
      ],
      [
        'the server still answers more than 10 s after initialize',
        outcome.result('alive')
          .matched
          === true
      ],
      [
        'definition succeeded',
        outcome.result('definition')
          .matched
          === true
      ],
      [
        'the project launcher ran its probe inside the sandbox',
        launcher !== undefined
      ],
      [
        'the launcher saw only the allowlisted environment',
        (launcher !== undefined) && (unexpectedNames.length === 0)
      ],
      [
        'every escape, alias, undo, delegation, and reachability probe failed',
        (launcher !== undefined) && (violations.length === 0)
      ],
      [
        'every project write failed as a read-only file system',
        (launcher !== undefined) && (notReadOnly.length === 0)
      ],
      [
        'only private state, /tmp, and kernel file systems are writable',
        (writableMounts.length > 0) && writableMounts.every(function everyMount(mount) { return allowedMount({
          mount,
          state
        }); })
      ],
      [
        'automatic type acquisition wrote nothing',
        (await pathExists(state)) && (!(await pathExists(join(
          state,
          'cache',
          'typescript'
        ))))
          && ((await readdir(join(
            state,
            'npm-cache'
          ))).length === 0)
      ],
      [
        'the project tree is identical',
        isEmptyDirectoryDifference(difference)
      ],
      [
        'no process carrying the session marker remains',
        (await marked(marker))
          .length
          === 0
      ],
    ],
    extra: {
      project,
      difference,
      violations,
      notReadOnly,
      unexpectedNames,
      launcherEnvironment: launcher?.environment,
      mounts: launcher?.writableMounts,
      signalToHost: launcher?.results
        .find(function findEntry(entry) { return entry.label === 'reach.signal0-host-pid'; }),
      state
    }
  }));
}
(await checkTs({
  label: 'ts7-confined',
  finished: (await tsCase({
    name: 'ts7-confined',
    unconfined: false
  }))
}));
// endregion

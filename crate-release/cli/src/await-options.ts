import { resolve } from 'node:path';

import { manifestFileName } from './constants.ts';
import {
  type CrateRegistry,
  findCrate,
} from './crate-registry.ts';
import { CrateReleaseError } from './error.ts';
import {
  type OlderVersionsRule,
  olderVersionsRuleOf,
} from './older-versions-on-crates-io.ts';
import {
  requiredValue,
  rootOf,
  splitArguments,
  switchGiven,
} from './option-parsing.ts';
import { readRepositoryReleaseFiles } from './repository-release-files.ts';
import { parseRunReference } from './run-results.ts';
import { parseCrateName } from './validate.ts';
import { assertReleaseVersion } from './version.ts';
import {
  parsePublishCheckSettings,
  type PublishCheckSettings,
  publishCheckOptionDefinitions,
} from './wait-options.ts';

/**
 Everything the release await needs, validated.
 */
export type AwaitOptions = PublishCheckSettings & {
  /**
   Absolute path of the repository root, where `gh` runs so it finds the repository.
   */
  readonly root: string;
  /**
   Name of the crate, as on crates.io.
   */
  readonly crateName: string;
  /**
   Repository-relative path of the crate's `Cargo.toml`, which holds the version a commit of the publish run must
   carry to be this release's.
   */
  readonly manifestPath: string;
  /**
   Numeric identifier of the release workflow run to wait for.
   */
  readonly releaseRunId: string;
  /**
   Version expected on crates.io and in the release.
   */
  readonly version: string;
  /**
   Whether to wait for the long checks beside the release to end too.
   */
  readonly waitForChecks: boolean;
  /**
   True to stop a rehearsal wait when its deciding jobs settled, without waiting for its long checks.
   */
  readonly noWaitForChecks?: boolean;
  /**
   True when the command line names the run as a rehearsal, which is also read from the release run's branch.
   */
  readonly rehearsal?: boolean;
  /**
   True when the rehearsal started only the archive builds and crate tests, never the two Git wrapper checks.
   */
  readonly buildAndTestOnly?: boolean;
  /**
   What becomes of the crate's older versions on crates.io once this one is out.
   */
  readonly olderVersions: OlderVersionsRule;
};

/**
 Option definitions of the await command in the `node:util` `parseArgs` format.
 */
const awaitOptionDefinitions = {
  'root': { type: 'string' },
  'crate': { type: 'string' },
  'wait-for-checks': { type: 'boolean' },
  'no-wait-for-checks': { type: 'boolean' },
  'dry-run': { type: 'boolean' },
  'build-and-test-only': { type: 'boolean' },
  ...publishCheckOptionDefinitions,
} as const;

/**
 Read and validate the command line of the await command.

 @param argv - arguments after the script path: options, then `<run> <version>`

 @param root - repository root used when `--root` is absent, or a function that finds it only when needed

 @param registry - the registry of releasable crates

 @returns the validated options

 @throws CrateReleaseError naming the argument and the valid form when anything is missing, malformed or unsafe

 @example
 ```ts
 parseAwaitArguments({ argv: ['--crate', 'c', '123', '1.0.0'], root: '/r', registry });
 ```
 */
export async function parseAwaitArguments({
  argv,
  root,
  registry,
}: {
  readonly argv: readonly string[];
  readonly root: string | (() => string);
  readonly registry: () => CrateRegistry;
}): Promise<AwaitOptions> {
  /**
   Options and positionals, split but not yet validated.
   */
  const raw = splitArguments({
    argv,
    options: awaitOptionDefinitions
  });
  /**
   The two positional arguments and anything beyond them.
   */
  const [reference, version, ...extra] = raw.positionals;
  if ((reference === undefined) || (version === undefined)
    || (extra.length > 0))
    throw new CrateReleaseError(
      `Expected exactly two arguments <run> <version> after the options, got ${String(raw.positionals
        .length)}.`,
    );
  /**
   The release run named by a run address or a bare identifier.
   */
  const releaseRun = parseRunReference(reference);
  if (!releaseRun.found)
    throw new CrateReleaseError(`<run>: ${releaseRun.reason}`);
  /**
   The crate, checked as a name and found in the registry.
   */
  const crateName = parseCrateName({
    option: '--crate',
    value: requiredValue({
      raw,
      name: 'crate'
    })
  });
  /**
   The registry of releasable crates.
   */
  const known = registry();
  /**
   The registry entry; the lookup refuses a crate that no release could have started for, instead of waiting on a
   version that never comes.
   */
  const entry = findCrate({
    registry: known,
    name: crateName
  });
  /**
   Absolute path of the repository root.
   */
  const rootPath = resolve(rootOf({
    raw,
    root
  }));
  /**
   Whether to wait for the long checks, when the command line names it.
   */
  const waitForChecks = switchGiven({
    raw,
    name: 'wait-for-checks'
  });
  /**
   Whether the command line asks to leave a rehearsal wait before its long checks end.
   */
  const noWaitForChecks = switchGiven({
    raw,
    name: 'no-wait-for-checks'
  });
  if (waitForChecks && noWaitForChecks)
    throw new CrateReleaseError('--wait-for-checks and --no-wait-for-checks cannot be combined.');
  /**
   Whether the command line names the run as a rehearsal.
   */
  const dryRun = switchGiven({
    raw,
    name: 'dry-run'
  });
  /**
   Whether the rehearsal started only the archive builds and crate tests, never the two Git wrapper checks.
   */
  const buildAndTestOnly = switchGiven({
    raw,
    name: 'build-and-test-only'
  });
  if (buildAndTestOnly && (!dryRun))
    throw new CrateReleaseError('--build-and-test-only only applies to a --dry-run rehearsal: a published version keeps all its checks.');
  /**
   The repository snapshot whose pin files name the dependents.
   */
  const repositoryFiles = await readRepositoryReleaseFiles({ root: rootPath });
  return {
    root: rootPath,
    crateName,
    manifestPath: `${entry.crateDirectory}/${manifestFileName}`,
    releaseRunId: releaseRun.value,
    version: assertReleaseVersion({
      option: '<version>',
      value: version
    }),
    waitForChecks,
    ...(noWaitForChecks ? { noWaitForChecks: true } : {}),
    ...(dryRun ? { rehearsal: true } : {}),
    ...(buildAndTestOnly ? { buildAndTestOnly: true } : {}),
    ...parsePublishCheckSettings({
      raw,
      entry,
    }),
    olderVersions: olderVersionsRuleOf({
      registry: known,
      crateName,
      repositoryFiles,
    }),
  };
}

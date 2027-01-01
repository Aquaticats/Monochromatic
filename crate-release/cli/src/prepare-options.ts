import { resolve } from 'node:path';

import { isObjectName } from './commit-request.ts';
import {
  type CrateRegistry,
  findCrate,
} from './crate-registry.ts';
import { CrateReleaseError } from './error.ts';
import {
  requiredValue,
  rootOf,
  splitArguments,
} from './option-parsing.ts';
import type { ReleaseSubject } from './release-guard.ts';
import {
  parseBranchName,
  parseCrateName,
  parseRepository,
} from './validate.ts';
import { assertReleaseVersion } from './version.ts';

/**
 What the release job asks before it checks out the commit it releases.
 */
export type PrepareOptions = {
  readonly subject: ReleaseSubject;
  /**
   Full object name of the commit to release.
   */
  readonly commit: string;
  /**
   The branch the release is dispatched on and the commit it pointed to then.
   */
  readonly branch: {
    readonly name: string;
    readonly head: string;
  };
  /**
   Absolute path of the workflow step's output file the release branch's name is written to.
   */
  readonly outputFile: string;
};

/**
 Option definitions of the command in the `node:util` `parseArgs` format.
 */
const prepareOptionDefinitions = {
  'root': { type: 'string' },
  'crate': { type: 'string' },
  'to': { type: 'string' },
  'commit': { type: 'string' },
  'branch': { type: 'string' },
  'branch-head': { type: 'string' },
  'repo': { type: 'string' },
  'output': { type: 'string' },
} as const;

/**
 Refuse a value that is not a full object name.

 @param option - option name for the message

 @param value - text under test

 @returns the value

 @throws CrateReleaseError for anything else
 */
function fullName({
  option,
  value,
}: {
  readonly option: string;
  readonly value: string;
}): string {
  if (!isObjectName(value))
    throw new CrateReleaseError(`${option} must be a full 40-digit lower-case object name, got ${JSON.stringify(value)}.`);
  return value;
}

/**
 Read and validate the command line of the command that prepares a release.

 @param argv - arguments after the script path: options only

 @param root - repository root used when `--root` is absent, or a function that finds it only when needed

 @param registry - the registry of releasable crates

 @returns the validated options

 @throws CrateReleaseError naming the argument and the valid form when anything is missing or malformed

 @example
 ```ts
 parsePrepareArguments({ argv: ['--crate', 'c', '--to', '1.0.0', '--commit', sha, '--branch', 'main', '--branch-head', sha, '--repo', 'o/r', '--output', '/t/o'], root: '/r', registry });
 ```
 */
export function parsePrepareArguments({
  argv,
  root,
  registry,
}: {
  readonly argv: readonly string[];
  readonly root: string | (() => string);
  readonly registry: () => CrateRegistry;
}): PrepareOptions {
  /**
   Options and positionals, split but not yet validated.
   */
  const raw = splitArguments({
    argv,
    options: prepareOptionDefinitions,
  });
  if (raw.positionals
    .length
    > 0)
    throw new CrateReleaseError(
      `The command takes options only, got ${JSON.stringify(raw.positionals)}.`,
    );
  /**
   The crate, checked as a name.
   */
  const crate = parseCrateName({
    option: '--crate',
    value: requiredValue({
      raw,
      name: 'crate',
    }),
  });
  /**
   The crate's registry entry.
   */
  const entry = findCrate({
    registry: registry(),
    name: crate,
  });
  /**
   The workflow output file.
   */
  const outputFile = requiredValue({
    raw,
    name: 'output',
  });
  if (!outputFile.startsWith('/'))
    throw new CrateReleaseError(`--output must be an absolute path, got ${JSON.stringify(outputFile)}.`);
  return {
    subject: {
      root: resolve(rootOf({
        raw,
        root,
      })),
      repo: parseRepository({
        option: '--repo',
        value: requiredValue({
          raw,
          name: 'repo',
        }),
      }),
      crate,
      version: assertReleaseVersion({
        option: '--to',
        value: requiredValue({
          raw,
          name: 'to',
        }),
      }),
      hasGithubRelease: entry.publishSettings
        .githubRelease
        !== undefined,
    },
    commit: fullName({
      option: '--commit',
      value: requiredValue({
        raw,
        name: 'commit',
      }),
    }),
    branch: {
      name: parseBranchName({
        option: '--branch',
        value: requiredValue({
          raw,
          name: 'branch',
        }),
      }),
      head: fullName({
        option: '--branch-head',
        value: requiredValue({
          raw,
          name: 'branch-head',
        }),
      }),
    },
    outputFile,
  };
}

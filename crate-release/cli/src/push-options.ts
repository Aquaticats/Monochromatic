import { resolve } from 'node:path';

import { releaseBranchNamespace } from './constants.ts';
import { CrateReleaseError } from './error.ts';
import {
  optionValue,
  requiredValue,
  rootOf,
  splitArguments,
} from './option-parsing.ts';
import {
  parseBranchName,
  parseRepository,
} from './validate.ts';

/**
 Everything the push of a release commit needs, validated.
 */
export type PushOptions = {
  /**
   Absolute path of the checkout that holds the release commit, where `git`, `cargo` and `gh` run.
   */
  readonly root: string;
  /**
   `owner/name` of the repository to push to.
   */
  readonly repo: string;
  /**
   Branch to append the commit to.
   */
  readonly branch: string;
  /**
   Absolute directory for the request files, outside the checkout so no file is ever committed.
   */
  readonly scratchDirectory: string;
  /**
   Absolute path of the workflow step's output file to append the created commit's object name to, when the release
   workflow passes its commit to the publish job. Absent when no caller needs the object name.
   */
  readonly commitOutputFile?: string;
};

/**
 Option definitions of the push command in the `node:util` `parseArgs` format.
 */
const pushOptionDefinitions = {
  'root': { type: 'string' },
  'repo': { type: 'string' },
  'branch': { type: 'string' },
  'scratch-dir': { type: 'string' },
  'commit-output': { type: 'string' },
} as const;

/**
 Read and validate the command line of the push command.

 @param argv - arguments after the script path: options only

 @param root - repository root used when `--root` is absent, or a function that finds it only when needed

 @returns the validated options

 @throws CrateReleaseError naming the argument and the valid form when anything is missing, malformed or unsafe

 @example
 ```ts
 parsePushArguments({ argv: ['--repo', 'o/r', '--branch', 'release/a-1.0.0', '--scratch-dir', '/t'], root: '/r' });
 ```
 */
export function parsePushArguments({
  argv,
  root,
}: {
  readonly argv: readonly string[];
  readonly root: string | (() => string);
}): PushOptions {
  /**
   Options and positionals, split but not yet validated.
   */
  const raw = splitArguments({
    argv,
    options: pushOptionDefinitions
  });
  if (raw.positionals
    .length
    > 0)
    throw new CrateReleaseError(
      `The push command takes options only, got ${JSON.stringify(raw.positionals)}.`,
    );
  /**
   The scratch directory as given.
   */
  const scratchDirectory = requiredValue({
    raw,
    name: 'scratch-dir'
  });
  if (!scratchDirectory.startsWith('/'))
    throw new CrateReleaseError(`--scratch-dir must be an absolute path, got ${JSON.stringify(scratchDirectory)}.`);
  /**
   The workflow output file, when the caller hands the created commit to a later job.
   */
  const commitOutput = optionValue({
    raw,
    name: 'commit-output'
  });
  if (commitOutput.found) {
    /**
     Whether the output path is absolute.
     */
    const isAbsolute = commitOutput.value
      .startsWith('/');
    /**
     Whether the output path is free of NUL.
     */
    const hasNoNul = !commitOutput.value
      .includes('\0');
    if ((!isAbsolute) || (!hasNoNul))
      throw new CrateReleaseError(
        `--commit-output must be an absolute path without NUL, got ${JSON.stringify(commitOutput.value)}.`,
      );
  }
  /**
   The branch the commit goes to, which only a release branch may be: the default branch gets the bump by a merge.
   */
  const branch = parseBranchName({
    option: '--branch',
    value: requiredValue({
      raw,
      name: 'branch'
    })
  });
  if (!branch.startsWith(releaseBranchNamespace))
    throw new CrateReleaseError(
      `--branch must be a release branch, one that starts with ${releaseBranchNamespace}, got ${JSON.stringify(branch)}.`,
    );
  return {
    root: resolve(rootOf({
      raw,
      root
    })),
    repo: parseRepository({
      option: '--repo',
      value: requiredValue({
        raw,
        name: 'repo'
      })
    }),
    branch,
    scratchDirectory,
    ...(commitOutput.found ? { commitOutputFile: commitOutput.value } : {}),
  };
}

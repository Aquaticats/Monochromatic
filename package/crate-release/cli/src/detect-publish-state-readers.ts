/**
 Process and repository readers the detect-publish-state program hands its decision.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { curlExistenceRetryFlags, } from '@monochromatic-dev/download-retry-core/ts';

import {
  cratesIoIndexBase,
  curlProgram,
  defaultCurlMaxTimeSeconds,
  defaultUserAgent,
  ghProgram,
  gitCatFileExistsOption,
  gitProgram,
  notFoundAnswer,
  originRemote,
  repositoryVariable,
} from './constants.ts';
import {
  type DetectionEffects,
  indexPathOf,
} from './detect-publish-state.ts';
import { CrateReleaseError, } from './error.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { readBranchCommit, } from './release-refs.ts';
import {
  type ProgramCall,
  type ProgramResult,
  spawnProgram,
} from './run-program.ts';

/**
 Environment variable that names the event the run was started by.
 */
export const eventVariable = 'EVENT_NAME';

/**
 Environment variable that names the commit a push started from.
 */
export const beforeShaVariable = 'BEFORE_SHA';

/**
 Environment variable that names the crate a manual dispatch selected.
 */
export const inputCrateVariable = 'INPUT_CRATE';

/**
 Read a variable the workflow step passes, as an empty text when it is not set.

 @param name - variable name

 @returns the value, or an empty text

 @example
 ```ts
 environment(eventVariable);
 ```
 */
export function environment(name: string): string {
  return process.env[name] ?? '';
}

/**
 Read a repository file of the working tree.

 @param manifest - repository-relative path

 @returns the file's text

 @throws Error when the file does not exist, which the decision reports as that crate's failure
 */
async function readWorkingManifest({
  root,
  manifest,
}: {
  readonly root: string;
  readonly manifest: string;
}): Promise<string> {
  return await readFile(
    resolve(
      root,
      manifest
    ),
    'utf8',
  );
}

/**
 The text `git show` printed for one file at one commit.

 @param commit - commit to read the file at

 @param manifest - repository-relative path of the file

 @returns the file's text, or a miss when that commit holds no such file, which is what a package move looks like

 @throws CrateReleaseError when git could not be started at all
 */
async function readManifestAtCommit({
  root,
  commit,
  manifest,
}: {
  readonly root: string;
  readonly commit: string;
  readonly manifest: string;
}): Promise<Lookup<string>> {
  /**
   How `git show` ended.
   */
  const result = await spawnProgram({
    program: gitProgram,
    args: [
      'show',
      `${commit}:${manifest}`,
    ],
    cwd: root,
    capture: true,
  });
  return result.status === 0
    ? foundValue(result.stdout)
    : missingValue(`commit ${commit} holds no ${manifest}`);
}

/**
 Make a commit readable in the checkout, fetching it when a shallow checkout lacks it.

 @param commit - commit to fetch, which the push reported as its pre-push head

 @throws CrateReleaseError when the commit is still unreadable, because no crate's version could then be compared
 */
async function ensureCommit({
  root,
  commit,
}: {
  readonly root: string;
  readonly commit: string;
}): Promise<void> {
  /**
   Whether the checkout already holds the commit.
   */
  const present = await spawnProgram({
    program: gitProgram,
    args: [
      'cat-file',
      gitCatFileExistsOption,
      `${commit}^{commit}`,
    ],
    cwd: root,
    capture: true,
  });
  if (present.status === 0)
    return;
  /**
   A depth-limited fetch writes shallow boundaries shared by all worktrees.
   Keep that optimization for shallow CI checkouts only.
   */
  const {
    status,
    stdout,
    stderr: historyError,
  } = await spawnProgram({
    program: gitProgram,
    args: [
      'rev-parse',
      '--is-shallow-repository',
    ],
    cwd: root,
    capture: true,
  });
  if (status !== 0)
    throw new CrateReleaseError(`Could not check the local repository history: ${historyError.trim()}`);
  /**
   How the fetch of that one commit ended.
   */
  const fetched = await spawnProgram({
    program: gitProgram,
    args: [
      'fetch',
      '--no-tags',
      '--no-write-fetch-head',
      ...(stdout.trim() === 'true' ? ['--depth=1'] : []),
      originRemote,
      commit,
    ],
    cwd: root,
    capture: true,
  });
  if (fetched.status !== 0) {
    /**
     Git's explanation can include a trailing line break.
     */
    const { stderr } = fetched;
    throw new CrateReleaseError(`git fetch could not bring ${commit}: ${stderr.trim()}`);
  }
}

/**
 Ask the crates.io index whether it lists a version of a crate.

 The sparse index answers one line per published version, each a JSON object whose `vers` field is the version.

 @param crate - crate name, which is also its name on crates.io

 @param version - version text

 @returns true when the index lists the version; false when it does not, and also when the query could not be made,
 because a version the index does not list is the one crates.io accepts

 @throws CrateReleaseError when curl could not be started at all
 */
async function indexListsVersion({
  root,
  crate,
  version,
}: {
  readonly root: string;
  readonly crate: string;
  readonly version: string;
}): Promise<boolean> {
  /**
   How curl ended.
   */
  const result = await spawnProgram({
    program: curlProgram,
    args: [
      '--silent',
      '--show-error',
      '--fail',
      ...curlExistenceRetryFlags(),
      '--max-time',
      String(defaultCurlMaxTimeSeconds),
      '--user-agent',
      defaultUserAgent,
      `${cratesIoIndexBase}/${indexPathOf(crate)}`,
    ],
    cwd: root,
    capture: true,
  });
  if (result.status !== 0)
    return false;
  return result.stdout
    .split('\n')
    .some(function listsVersion(line) {
      if (line.trim() === '')
        return false;
      try {
        /**
         One entry of the index, whose fields this program only partly reads.
         */
        const entry: unknown = JSON.parse(line);
        return ((typeof entry) === 'object') && (entry !== null)
          && (Reflect.get(
            entry,
            'vers',
          ) === version);
      }
      catch (error) {
        console.log(`the index answered a line this program cannot read, so it is not counted: ${caughtValueText(error)}`);
        return false;
      }
    });
}


/**
 Ask GitHub whether a release tag exists. Releases are immutable here, so a tag that exists cannot be given other files.

 @param root - directory `gh` runs in

 @param repository - the repository as `owner/name`

 @param tag - tag name

 @returns whether the tag exists, or why that could not be told: a rate limit or an outage must not read as absent

 @example
 ```ts
 await releaseTagExists({ root: process.cwd(), repository: 'Aquaticats/Monochromatic', tag: 'a-v1.0.0' });
 ```
 */
export async function releaseTagExists({
  root,
  repository,
  tag,
}: {
  readonly root: string;
  readonly repository: string;
  readonly tag: string;
}): Promise<Lookup<boolean>> {
  if (repository === '')
    return missingValue(`${repositoryVariable} is not set, so the tag ${tag} could not be looked up; run this program as a workflow step.`);
  try {
    /**
     How the lookup ended.
     */
    const result = await spawnProgram({
      program: ghProgram,
      args: [
        'api',
        `repos/${repository}/git/ref/tags/${tag}`,
      ],
      cwd: root,
      capture: true,
    });
    if (result.status === 0)
      return foundValue(true);
    if (`${result.stdout}${result.stderr}`.includes(notFoundAnswer))
      return foundValue(false);
    /**
     What `gh` said, without its trailing line break.
     */
    const why = result.stderr
      .trim();
    return missingValue(`gh could not say whether the tag ${tag} exists: ${why}`);
  }
  catch (error) {
    if (!(error instanceof CrateReleaseError))
      throw error;
    return missingValue(`gh could not say whether the tag ${tag} exists: ${caughtValueText(error)}`);
  }
}

/**
 Run one program call and capture its output, as the reference lookups need it.

 @param call - program, arguments and working directory

 @returns the exit status and the captured text
 */
async function runCaptured(call: ProgramCall,): Promise<ProgramResult> {
  return await spawnProgram({
    ...call,
    capture: true,
  },);
}

/**
 Build the readers and index query for one repository root.

 @param root - repository root every path is read below

 @returns effects that read manifests, commits and the crates.io index from that root

 @example
 ```ts
 createDetectionEffects({ root: process.cwd() });
 ```
 */
export function createDetectionEffects({
  root,
}: {
  readonly root: string;
},): DetectionEffects {
  return {
    readWorkingManifest: function readWorkingManifestOfRoot({
      manifest,
    }: {
      readonly manifest: string;
    },): Promise<string> {
      return readWorkingManifest({
        root,
        manifest,
      },);
    },
    ensureCommit: function ensureCommitOfRoot(commit: string,): Promise<void> {
      return ensureCommit({
        root,
        commit,
      },);
    },
    readManifestAtCommit: function readManifestAtCommitOfRoot({
      commit,
      manifest,
    }: {
      readonly commit: string;
      readonly manifest: string;
    },): Promise<Lookup<string>> {
      return readManifestAtCommit({
        root,
        commit,
        manifest,
      },);
    },
    indexListsVersion: function indexListsVersionOfRoot({
      crate,
      version,
    }: {
      readonly crate: string;
      readonly version: string;
    },): Promise<boolean> {
      return indexListsVersion({
        root,
        crate,
        version,
      },);
    },
    releaseTagExists: async function releaseTagExistsOfRoot({ tag, }: { readonly tag: string; },): Promise<boolean> {
      /**
       Whether the tag exists, or why that cannot be told.
       */
      const exists = await releaseTagExists({
        root,
        repository: environment(repositoryVariable,),
        tag,
      },);
      if (!exists.found)
        throw new CrateReleaseError(exists.reason,);
      return exists.value;
    },
    releaseBranchExists: async function releaseBranchExistsOfRoot({ branch, }: { readonly branch: string; },): Promise<boolean> {
      /**
       Where the branch is, when it exists.
       */
      const head = await readBranchCommit({
        access: {
          root,
          repo: environment(repositoryVariable,),
          run: runCaptured,
        },
        branch,
      },);
      return head.found;
    },
  };
}

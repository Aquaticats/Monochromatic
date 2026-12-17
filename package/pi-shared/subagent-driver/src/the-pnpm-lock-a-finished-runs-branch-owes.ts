/**
 What a finished run's branch owes its pnpm lockfile: a package the branch adds as a workspace member needs an importer entry in
 `pnpm-lock.yaml`, and a manifest whose dependency fields changed needs its importer entry to change with it.

 The step runs in the launcher once a run's unit has ended, before the worktree is weighed for removal, and reports at most one line
 the run's summary carries beside its own fields. A branch whose manifest and lock agree, a run without a worktree of its own, and a
 checkout with no `pnpm-workspace.yaml` all answer with no line. A file the step cannot read, and a git question that failed, are said
 in the line instead of reading as a pass.

 @module
 */

import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  failureOf,
  oneLineOf,
} from './one-line-of-a-programs-output.ts';
import {
  type ManifestDependencies,
  manifestDependenciesIn,
} from './reading-the-dependency-fields-of-a-manifest.ts';
import {
  importerKeyOf,
  importersIn,
  workspacePatternsIn,
} from './reading-the-pnpm-workspace-patterns-and-lock-importers.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import type { CommandOutput, } from './run-command.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

//region Constants

/**
 The file whose importers are checked, at the root of a worktree.
 */
const LOCK_FILE_NAME = 'pnpm-lock.yaml';

/**
 The file whose packages patterns say which manifests are workspace members.
 */
const WORKSPACE_FILE_NAME = 'pnpm-workspace.yaml';

/**
 The command the line names to mend a branch whose manifests and lock disagree.
 */
const MENDING_COMMAND = 'mise exec -- pnpm install --lockfile-only';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The status a command that answered to its end carries when it succeeded.
 */
const SUCCESS_STATUS = 0;

/**
 The status the runner gives a command that never answered, which is not a status a git command returns.
 */
const NO_ANSWER_STATUS = -1;

/**
 The separator between findings within the one line.
 */
const FINDING_SEPARATOR = '; ';

//endregion Constants

//region Types

/**
 What checking a branch's manifests against its lockfile needs: the branch's start, the worktree it is checked out in, and how git
 is asked.
 */
export type PnpmLockCheckRequest = {
  /**
   The commit or branch the run's branch began at.
   */
  readonly base: string;

  /**
   The worktree the run worked in.
   */
  readonly worktree: string;

  /**
   Whether the run worked in the main checkout itself, which has no branch of its own and is left alone.
   */
  readonly readOnlyInMain: boolean;

  /**
   How one git question is asked.
   */
  readonly git: GitRunner;
};

/**
 What checking a branch answered: the one line the summary carries, or nothing when the branch's manifests and lock agree.
 */
export type PnpmLockCheckAnswer = {
  /**
   The one line the run's summary carries, absent when there is nothing to say.
   */
  readonly line?: string;
};

/**
 What reading one file at a commit gave: its text, or why it could not be read.
 */
type FileAtCommit = {
  readonly text?: string;
  readonly problem?: string;
};

/**
 What reading where the branch began gave: its commit, or why it could not be read.
 */
type BranchStart = {
  readonly commit?: string;
  readonly problem?: string;
};

//endregion Types

//region The git readers

/**
 Wraps the git runner so a question that throws is answered as a command that ended without an answer.

 @param git - how one git question is asked

 @returns a git runner that never throws
 */
function gitThatNeverThrows({ git }: { readonly git: GitRunner },): GitRunner {
  return async function ask(request,) {
    try {
      return await git(request,);
    }
    catch (error) {
      return {
        status: NO_ANSWER_STATUS,
        stdout: '',
        stderr: '',
        problem: caughtValueText(error,),
      };
    }
  };
}

/**
 Reads one file as a branch commit holds it.

 @param git - the git runner that never throws

 @param worktree - the worktree to ask in

 @param commit - the commit or ref to read the file from

 @param path - the file's path relative to the worktree

 @returns the file's text, or why it could not be read
 */
async function fileAtCommit({
  git,
  worktree,
  commit,
  path,
}: {
  readonly git: GitRunner;
  readonly worktree: string;
  readonly commit: string;
  readonly path: string;
}): Promise<FileAtCommit> {
  /**
   What git answered for `git show <commit>:<path>`.
   */
  const answered: CommandOutput = await git({
    folder: worktree,
    words: [
      'show',
      `${commit}:${path}`,
    ],
  },);
  if (answered.status === SUCCESS_STATUS) {
    return { text: answered.stdout, };
  }
  return { problem: `git show ${commit}:${path} answered status ${String(answered.status,)}: ${failureOf({ answered, },)}`, };
}

/**
 Reads the commit where the branch began, which is the merge base of the branch's base and its HEAD.

 @param git - the git runner that never throws

 @param worktree - the worktree the branch is checked out in

 @param base - the commit or branch the run's branch began at

 @returns the commit's id, or why it could not be read
 */
async function branchStartIn({
  git,
  worktree,
  base,
}: {
  readonly git: GitRunner;
  readonly worktree: string;
  readonly base: string;
}): Promise<BranchStart> {
  /**
   What git answered about the branch's start.
   */
  const answered: CommandOutput = await git({
    folder: worktree,
    words: [
      'merge-base',
      base,
      'HEAD',
    ],
  },);
  if (answered.status !== SUCCESS_STATUS) {
    return { problem: `git merge-base ${base} HEAD answered status ${String(answered.status,)}: ${failureOf({ answered, },)}`, };
  }
  /**
   The commit the branch began at, on one line.
   */
  const commit = oneLineOf({ text: answered.stdout, },);
  return (commit === '')
    ? { problem: `git merge-base ${base} HEAD named no commit`, }
    : { commit, };
}

//endregion The git readers

//region The check

/**
 Builds the one line the summary carries from the findings, or nothing when there are none.

 @param findings - what the branch's manifests and lock disagreed about

 @returns the answer with its line, or an empty answer
 */
function answerOf({ findings }: { readonly findings: readonly string[] },): PnpmLockCheckAnswer {
  if (findings.length === 0) {
    return {};
  }
  return {
    line: `package lock: ${oneLineOf({ text: findings.join(FINDING_SEPARATOR,), },)}; run \`${MENDING_COMMAND}\` in the worktree and commit ${LOCK_FILE_NAME}`,
  };
}

/**
 Reads one changed manifest and answers what it disagrees about with the branch's lockfile.

 @param git - the git runner that never throws

 @param worktree - the worktree to ask in

 @param commit - where the branch began

 @param manifest - the manifest's path and importer key

 @param importers - the lockfile importers at the branch's HEAD and at its start

 @returns the findings for this manifest, empty when it agrees
 */
async function findingsForManifest({
  git,
  worktree,
  commit,
  manifest,
  importers,
}: {
  readonly git: GitRunner;
  readonly worktree: string;
  readonly commit: string;
  readonly manifest: {
    readonly path: string;
    readonly key: string;
  };
  readonly importers: {
    readonly head: ReadonlyMap<string, string>;
    readonly start: ReadonlyMap<string, string>;
  };
}): Promise<readonly string[]> {
  /**
   The manifest as the branch's HEAD holds it and as the branch began with it.
   */
  const [headManifest, baseManifest,] = await Promise.all([
    fileAtCommit({
      git,
      worktree,
      commit: 'HEAD',
      path: manifest.path,
    },),
    fileAtCommit({
      git,
      worktree,
      commit,
      path: manifest.path,
    },),
  ],);
  if (headManifest.text === undefined) {
    return [`${manifest.path} could not be read at HEAD (${headManifest.problem ?? 'it is not there'})`];
  }
  /**
   The manifest's dependency fields at the branch's HEAD.
   */
  const head: ManifestDependencies = manifestDependenciesIn({ manifestText: headManifest.text, },);
  if (!head.parsed) {
    return [`${manifest.path} ${head.problem}`];
  }
  /**
   Whether the branch added this manifest rather than changing one.
   */
  const added = baseManifest.text === undefined;
  /**
   The lockfile importers at the branch's HEAD.
   */
  const headImporters = importers.head;
  if (!headImporters.has(manifest.key,)) {
    return [added
      ? `adds workspace package ${manifest.key} (${manifest.path}) without an entry in ${LOCK_FILE_NAME}`
      : `changes ${manifest.path} while ${LOCK_FILE_NAME} has no entry for ${manifest.key}`];
  }
  if (added) {
    return [];
  }
  /**
   The manifest's dependency fields where the branch began.
   */
  const base = manifestDependenciesIn({ manifestText: baseManifest.text ?? '', },);
  if (!base.parsed) {
    return [`${manifest.path} could not be read at the branch start (${base.problem})`];
  }
  if (base.signature === head.signature) {
    return [];
  }
  /**
   The lockfile importers at the branch's start.
   */
  const startImporters = importers.start;
  /**
   This importer's block at the branch's start.
   */
  const startBlock = startImporters.get(manifest.key,);
  /**
   This importer's block at the branch's HEAD.
   */
  const headBlock = headImporters.get(manifest.key,);
  if (startBlock !== headBlock) {
    return [];
  }
  return [`changes dependencies of ${manifest.path} without updating its entry in ${LOCK_FILE_NAME}`];
}

/**
 Checks one finished run's branch: every workspace manifest the branch changed or added is read against the branch's lockfile, and
 each disagreement with `pnpm-lock.yaml` is named in one line.

 @param base - the commit or branch the run's branch began at

 @param worktree - the worktree the run worked in

 @param readOnlyInMain - whether the run worked in the main checkout itself, which is left alone

 @param git - how one git question is asked

 @returns the one line the summary carries, or nothing when the branch's manifests and lock agree or nothing is checkable

 @example
 ```ts
 const answer = await checkPnpmLockOfABranch({ base: 'main', worktree: '/repo/.claude/worktrees/pi-a', readOnlyInMain: false, git, });
 ```
 */
export async function checkPnpmLockOfABranch({
  base,
  worktree,
  readOnlyInMain,
  git,
}: PnpmLockCheckRequest,): Promise<PnpmLockCheckAnswer> {
  if (readOnlyInMain) {
    return {};
  }
  try {
    /**
     The workspace file's text.
     */
    const workspaceText = await readOrdinaryFile(join(
      worktree,
      WORKSPACE_FILE_NAME,
    ),);
    /**
     The workspace's package patterns.
     */
    const patterns = workspacePatternsIn({ text: workspaceText, },);
    if (patterns.length === 0) {
      return {};
    }
    /**
     The git runner that answers every failure as a command that ended.
     */
    const ask = gitThatNeverThrows({ git, },);
    /**
     Where the branch began.
     */
    const start = await branchStartIn({
      git: ask,
      worktree,
      base,
    },);
    if (start.commit === undefined) {
      return { line: `package lock: not checked, ${start.problem ?? 'the branch start could not be read'}`, };
    }
    /**
     What git answered about the paths the branch changed.
     */
    const changed = await ask({
      folder: worktree,
      words: [
        'diff',
        '--name-only',
        '-z',
        '--diff-filter=ACMR',
        `${start.commit}...HEAD`,
      ],
    },);
    if (changed.status !== SUCCESS_STATUS) {
      return { line: `package lock: not checked, git diff answered status ${String(changed.status,)}: ${failureOf({ answered: changed, },)}`, };
    }
    /**
     The changed workspace manifests, with the importer key each one owes a block for.
     */
    const changedManifests: {
      readonly path: string;
      readonly key: string;
    }[] = [];
    /**
     The paths the branch changed, as git printed them.
     */
    const changedPaths = changed.stdout;
    for (const path of changedPaths.split('\0',)) {
      if (path === '') {
        continue;
      }
      /**
       The importer key the manifest path maps to, when it is one the workspace holds.
       */
      const key = importerKeyOf({
        path,
        patterns,
      },);
      if (key.workspace) {
        changedManifests.push({
          path,
          key: key.key,
        },);
      }
    }
    if (changedManifests.length === 0) {
      return {};
    }
    /**
     The lockfile as the branch's HEAD holds it, and as the branch began with it.
     */
    const [headLock, baseLock,] = await Promise.all([
      fileAtCommit({
        git: ask,
        worktree,
        commit: 'HEAD',
        path: LOCK_FILE_NAME,
      },),
      fileAtCommit({
        git: ask,
        worktree,
        commit: start.commit,
        path: LOCK_FILE_NAME,
      },),
    ],);
    if (headLock.text === undefined) {
      return { line: `package lock: not checked, ${headLock.problem ?? `${LOCK_FILE_NAME} could not be read at HEAD`}`, };
    }
    /**
     The importer blocks of the branch's HEAD and of its start.
     */
    const importers = {
      head: importersIn({ lockText: headLock.text, },),
      start: (baseLock.text === undefined)
        ? new Map<string, string>()
        : importersIn({ lockText: baseLock.text, },),
    };
    /**
     One list of findings per changed manifest.
     */
    const findingsByManifest = await Promise.all(changedManifests.map(async function oneManifest(manifest,) {
      return await findingsForManifest({
        git: ask,
        worktree,
        commit: start.commit ?? '',
        manifest,
        importers,
      },);
    },),);
    return answerOf({ findings: findingsByManifest.flat(), },);
  }
  catch (error) {
    // A workspace file that is not there is a checkout with no workspace, whose branch owes no importer; any other failure is a check
    // that could not be made, and saying so keeps the branch from reading as a pass.
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return {};
    }
    return { line: `package lock: not checked, ${oneLineOf({ text: caughtValueText(error,), },)}`, };
  }
}

//endregion The check

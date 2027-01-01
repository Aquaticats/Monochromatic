/**
 The disposable checkout the forbidden-strings scan suite drives: a real Git repository with the history a case describes,
 built by the system Git so nothing the scan reads is a stand-in.

 Every fixture gets its own repository, its own Git identity and its own order of commits, so a case reads a history the
 way it wrote one. Links and submodule gitlinks are the two tree entries a content scan cannot open, and both need the
 index rather than a working-tree write, which is why the helpers below stage them by hand.

 Every call is asynchronous: the suite starts these helpers in the same event loop as the cases, and a synchronous file
 write would block the test file's other work for as long as the filesystem takes.

 @module
 */

import {
  mkdir,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import { WORKFLOW_FILE_PATH as testedWorkflowFilePath } from '../dist/final/node/ci-push-checks-testing.mjs';
import { collect, } from './github-actions-step-fixture-process.ts';

/**
 The real Git every fixture command runs, by absolute path.

 The scan under test reaches a recording stand-in first on its own `PATH`, so the fixture cannot use the name: it would
 record itself.
 */
export const REAL_GIT: string = standingGitProgram;

/**
 The mode Git records for a submodule entry, which `git update-index --cacheinfo` takes as a mode string.
 */
const GITLINK_CACHEINFO_MODE = '160000';

/**
 The workflow file's path in the repository, which is where a baseline candidate's own copy is read.

 The scan under test reads the same constant, so a case can never commit its revisions to a file the scan does not read.
 */
export const WORKFLOW_FILE_PATH: string = testedWorkflowFilePath;

/**
 The two workflow revisions a case can commit: the real one, whose push runs prove their head tree, and one from before the
 scope marker, whose runs scanned only their own push range.
 */
export type WorkflowRevision = {
  /**
   The repository's real workflow file, which carries the validated-tree marker.
   */
  readonly marked: string;
  /**
   A stand-in revision without the marker, which no run may stand as a baseline for.
   */
  readonly markerFree: string;
};

/**
 One file of a fixture repository.
 */
export type PutRequest = {
  /**
   Path relative to the repository root.
   */
  readonly path: string;
  /**
   The file's whole content.
   */
  readonly content: string;
};

/**
 One file whose name is given as raw bytes.
 */
export type PutRawNameRequest = {
  /**
   The name's bytes, relative to the repository root.
   */
  readonly nameBytes: Buffer;
  /**
   The file's whole content.
   */
  readonly content: string;
};

/**
 One symbolic link of a fixture repository.
 */
export type LinkRequest = {
  /**
   Path relative to the repository root.
   */
  readonly path: string;
  /**
   The link's stored target text, resolved against the link's own folder.
   */
  readonly target: string;
};

/**
 One submodule entry of a fixture repository.
 */
export type GitlinkRequest = {
  /**
   Path relative to the repository root.
   */
  readonly path: string;
  /**
   The label of the fixture commit the entry records.
   */
  readonly targetLabel: string;
};

/**
 A disposable Git repository with the history a case describes.
 */
export type ScanFixtureRepository = {
  /**
   The repository's folder, which is also the checkout the scan runs in.
   */
  readonly folder: string;
  /**
   Writes one file, creating its parent folders, relative to the repository root.
   */
  readonly put: (request: PutRequest,) => Promise<void>;
  /**
   Writes one file whose name is given as raw bytes, for a case that pins what the scan does with a path no argument of a
   program can carry.
   */
  readonly putRawName: (request: PutRawNameRequest,) => Promise<void>;
  /**
   Creates one symbolic link whose stored target text the repository records.
   */
  readonly link: (request: LinkRequest,) => Promise<void>;
  /**
   Records a submodule entry at one path, pointing at a commit the fixture already made.
   */
  readonly gitlink: (request: GitlinkRequest,) => Promise<void>;
  /**
   Stages everything in the repository and commits it under a label.
   */
  readonly commit: (label: string,) => Promise<string>;
  /**
   Commits exactly what the index holds, for an entry `git add --all` cannot stage.
   */
  readonly commitIndex: (label: string,) => Promise<string>;
  /**
   Answers the object name of a commit the fixture made.
   */
  readonly sha: (label: string,) => string;
  /**
   Runs one Git command in the repository with the fixture's own identity.
   */
  readonly git: (args: readonly string[],) => Promise<string>;
  /**
   Writes the workflow file at the current head, with or without the scope-semantics marker.
   */
  readonly writeWorkflowRevision: (marked: boolean,) => Promise<void>;
  /**
   Cuts the history behind each named commit, so the repository holds those commits the way a runner's checkout does after
   one `git fetch --depth=1` for each of them.
   */
  readonly cutHistoryBehind: (labels: readonly string[],) => Promise<void>;
};

/**
 One commit the fixture wrote, under the label a case refers to it by.
 */
type RecordedCommit = {
  /**
   The label the case chose, such as `A` or `P`.
   */
  readonly label: string;
  /**
   The commit's object name.
   */
  readonly sha: string;
};

/**
 Creates the repository, its Git identity and its first branch.

 @param folder - The repository's own folder

 @param workflowRevision - The two workflow revisions a case may commit

 @returns The repository, ready for a case to write history into

 @example
 ```ts
 const repository = await createScanFixtureRepository({ folder, workflowRevision, });
 await repository.put({ path: 'x.txt', content: 'clean\n' });
 ```
 */
export async function createScanFixtureRepository(
  {
    folder,
    workflowRevision,
  }: {
    readonly folder: string;
    readonly workflowRevision: WorkflowRevision;
  },
): Promise<ScanFixtureRepository> {
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Every commit the fixture wrote, by the label its case refers to.
   */
  const commits: RecordedCommit[] = [];
  /**
   Git's environment for the fixture: no system or user configuration, and a fixed identity, so a command sees only what
   this fixture wrote and a commit's object name depends on nothing on this machine.
   */
  const gitEnvironment: Readonly<Record<string, string>> = {
    ...fixtureGitEnvironment(),
    HOME: dirname(folder,),
    GIT_AUTHOR_NAME: 'forbidden-strings fixture',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'forbidden-strings fixture',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
  };

  /**
   Runs one Git command in the repository and answers its standard output.

   @param args - The arguments, each arriving as one argument whatever bytes it holds

   @returns Standard output without its trailing line break
   */
  async function git(args: readonly string[],): Promise<string> {
    /**
     What the command left behind: its status and the two streams the fixture reads a failure from.
     */
    const answer = await collect({
      command: [
        REAL_GIT,
        '-c',
        'commit.gpgsign=false',
        '-c',
        'core.hooksPath=/dev/null',
        ...args,
      ],
      env: { ...gitEnvironment, },
      cwd: folder,
    },);
    if (answer.status !== 0) {
      throw new Error(
        `\`git ${args.join(' ',)}\` ended with status ${String(answer.status,)} in ${folder}: ${answer.stderr
          .trimEnd()}`,
      );
    }
    return answer.stdout
      .trimEnd();
  }

  /**
   Stores one commit's object name under its label.

   @param label - The label the case refers to the commit by

   @returns The commit's object name
   */
  async function record(label: string,): Promise<string> {
    /**
     The commit that was just made.
     */
    const sha = await git([
      'rev-parse',
      'HEAD',
    ],);
    commits.push({
      label,
      sha,
    },);
    return sha;
  }

  /**
   Commits exactly what the index holds.

   @param label - The label the case refers to the commit by

   @returns The commit's object name
   */
  async function commitIndex(label: string,): Promise<string> {
    await git([
      'commit',
      '--quiet',
      '--message',
      label,
    ],);
    return await record(label,);
  }

  /**
   Answers the label a case gave a commit, and refuses a label no commit carries.

   @param label - The label the case chose

   @returns The commit recorded under it

   @throws {@link Error} When no commit carries that label
   */
  function labelOf(label: string,): RecordedCommit {
    /**
     The commit the case labelled, when it exists.
     */
    const found = commits.find(function labelled(commit: RecordedCommit,) {
      return commit.label === label;
    },);
    if (found === undefined) {
      throw new Error(
        `The fixture has no commit labelled ${label}. Write the history a case refers to before asking for it.`,
      );
    }
    return found;
  }

  /**
   Writes one file of the repository, creating its parent folders.
   */
  async function put({
    path,
    content,
  }: PutRequest,): Promise<void> {
    /**
     The file's whole path.
     */
    const absolute = join(
      folder,
      path,
    );
    await mkdir(
      dirname(absolute,),
      { recursive: true, },
    );
    await writeFile(
      absolute,
      content,
    );
  }

  await git([
    'init',
    '--quiet',
    '--initial-branch=main',
  ],);

  return {
    folder,
    put,
    async putRawName({
      nameBytes,
      content,
    }: PutRawNameRequest,): Promise<void> {
      // A path with bytes that are not valid UTF-8 can only be written from a Buffer: JavaScript text cannot express it.
      await writeFile(
        Buffer.concat([
          Buffer.from(`${folder}/`,),
          nameBytes,
        ],),
        content,
      );
    },
    async link({
      path,
      target,
    }: LinkRequest,): Promise<void> {
      /**
       The link's whole path.
       */
      const absolute = join(
        folder,
        path,
      );
      await mkdir(
        dirname(absolute,),
        { recursive: true, },
      );
      // The link's stored text is exactly the target: Git records that text, never what it resolves to.
      await symlink(
        target,
        absolute,
      );
    },
    async gitlink({
      path,
      targetLabel,
    }: GitlinkRequest,): Promise<void> {
      /**
       The commit the entry records.
       */
      const target = labelOf(targetLabel,);
      // `160000,<sha>,<path>` is Git's `--cacheinfo` shape: the tree mode, the recorded object and the path.
      await git([
        'update-index',
        '--add',
        '--cacheinfo',
        `${GITLINK_CACHEINFO_MODE},${target.sha},${path}`,
      ],);
    },
    async commit(label: string,): Promise<string> {
      await git([
        'add',
        '--all',
      ],);
      return await commitIndex(label,);
    },
    commitIndex,
    sha(label: string,): string {
      return labelOf(label,)
        .sha;
    },
    git,
    async writeWorkflowRevision(marked: boolean,): Promise<void> {
      await put({
        path: WORKFLOW_FILE_PATH,
        content: (marked ? workflowRevision.marked : workflowRevision.markerFree),
      },);
    },
    async cutHistoryBehind(labels: readonly string[],): Promise<void> {
      // `.git/shallow` lists the commits Git treats as having no parents, which is all a depth-one fetch leaves of them.
      await put({
        path: '.git/shallow',
        content: labels.map(function lineOf(label: string,) {
          return `${labelOf(label,)
            .sha}\n`;
        },)
          .join('',),
      },);
    },
  };
}

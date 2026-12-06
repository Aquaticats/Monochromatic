/**
 The disposable checkout the forbidden-strings scan suite drives: a real Git repository with the history a case describes,
 built by the system Git so nothing the scan reads is a stand-in.

 Every fixture gets its own repository, its own Git identity and its own commit timestamps' order, so a case reads a
 history the way it wrote one. Links and submodule gitlinks are the two tree entries a content scan cannot open, and both
 need the index rather than a working-tree write, which is why the helpers below stage them by hand.

 @module
 */

import { execFileSync, } from 'node:child_process';
import {
  mkdirSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs';
import { dirname, join, } from 'node:path';

/**
 The real Git every fixture command runs, by absolute path.

 The scan under test reaches a recording stand-in first on its own `PATH`, so the fixture cannot use the name: it would
 record itself.
 */
export const REAL_GIT = '/usr/bin/git';

/**
 The mode Git records for a submodule entry, which `git update-index --cacheinfo` takes as a decimal-free mode string.
 */
const GITLINK_CACHEINFO_MODE = '160000';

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
  readonly put: (request: PutRequest,) => void;
  /**
   Writes one file whose name is given as raw bytes, for a case that pins what the scan does with a path no argument of a
   program can carry.
   */
  readonly putRawName: (request: PutRawNameRequest,) => void;
  /**
   Creates one symbolic link whose stored target text the repository records.
   */
  readonly link: (request: LinkRequest,) => void;
  /**
   Records a submodule entry at one path, pointing at a commit the fixture already made.
   */
  readonly gitlink: (request: GitlinkRequest,) => void;
  /**
   Stages everything in the repository and commits it under a label.
   */
  readonly commit: (label: string,) => string;
  /**
   Commits exactly what the index holds, for an entry `git add --all` cannot stage.
   */
  readonly commitIndex: (label: string,) => string;
  /**
   Answers the object name of a commit the fixture made.
   */
  readonly sha: (label: string,) => string;
  /**
   Runs one Git command in the repository with the fixture's own identity.
   */
  readonly git: (args: readonly string[],) => string;
  /**
   Writes the workflow file at the current head, with or without the scope-semantics marker.
   */
  readonly writeWorkflowRevision: (marked: boolean,) => void;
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
 Creates the repository, its Git identity and its first branch.

 @returns The repository, ready for a case to write history into

 @example
 ```ts
 const repository = createScanFixtureRepository({ folder, });
 repository.put({ path: 'x.txt', content: 'clean\n', });
 ```
 */
export function createScanFixtureRepository({ folder, workflowRevision, }: { readonly folder: string; readonly workflowRevision: WorkflowRevision; },): ScanFixtureRepository {
  mkdirSync(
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
    HOME: dirname(folder,),
    GIT_CONFIG_NOSYSTEM: '1',
    GIT_CONFIG_GLOBAL: join(dirname(folder,), 'no-global-config',),
    GIT_AUTHOR_NAME: 'forbidden-strings fixture',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'forbidden-strings fixture',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
  };
  /**
   Runs one Git command in the repository.
   */
  function git(args: readonly string[],): string {
    return execFileSync(
      REAL_GIT,
      [
        '-c',
        'commit.gpgsign=false',
        '-c',
        'core.hooksPath=/dev/null',
        ...args,
      ],
      {
        cwd: folder,
        env: { ...gitEnvironment, },
        encoding: 'utf8',
      },
    )
      .trimEnd();
  }

  git(['init', '--quiet', '--initial-branch=main',],);

  /**
   Writes one file of the repository.
   */
  function put({ path, content, }: PutRequest,): void {
    /**
     The file's whole path.
     */
    const absolute = join(
      folder,
      path,
    );
    mkdirSync(dirname(absolute,), { recursive: true, },);
    writeFileSync(
      absolute,
      content,
    );
  }

  /**
   Records one commit's object name under its label.
   */
  function record(label: string,): string {
    /**
     The commit that was just made.
     */
    const sha = git([ 'rev-parse', 'HEAD', ],);
    commits.push({
      label,
      sha,
    },);
    return sha;
  }

  /**
   Commits exactly what the index holds.
   */
  function commitIndex(label: string,): string {
    git([ 'commit', '--quiet', '--message', label, ],);
    return record(label,);
  }

  /**
   Stages everything in the repository and commits it.
   */
  function commit(label: string,): string {
    git([ 'add', '--all', ],);
    return commitIndex(label,);
  }

  /**
   Answers the label a case gave a commit, and refuses a label no commit carries.
   */
  function labelledSha(label: string,): string {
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
    return found.sha;
  }

  return {
    folder,
    put,
    putRawName({ nameBytes, content, }: PutRawNameRequest,): void {
      // A path with bytes that are not valid UTF-8 can only be written from a Buffer: JavaScript text cannot express it.
      writeFileSync(
        Buffer.concat([
          Buffer.from(`${folder}/`,),
          nameBytes,
        ],),
        content,
      );
    },
    link({ path, target, }: LinkRequest,): void {
      /**
       The link's whole path.
       */
      const absolute = join(
        folder,
        path,
      );
      mkdirSync(dirname(absolute,), { recursive: true, },);
      // The link's stored text is exactly the target: Git records that text, never what it resolves to.
      symlinkSync(
        target,
        absolute,
      );
    },
    gitlink({ path, targetLabel, }: GitlinkRequest,): void {
      /**
       The commit the entry records, found by the label the case gave it.
       */
      const target = commits.find(function labelled(commit: RecordedCommit,) {
        return commit.label === targetLabel;
      },);
      if (target === undefined) {
        throw new Error(
          `The fixture has no commit labelled ${targetLabel}, so a gitlink cannot point at it. Label a commit before recording a gitlink at ${path}.`,
        );
      }
      git([
        'update-index',
        '--add',
        '--cacheinfo',
        `${GITLINK_CACHEINFO_MODE},${target.sha},${path}`,
      ],);
    },
    commit,
    commitIndex,
    sha: labelledSha,
    git,
    writeWorkflowRevision(marked: boolean,): void {
      put({
        path: WORKFLOW_FILE_PATH,
        content: (marked ? workflowRevision.marked : workflowRevision.markerFree),
      },);
    },
  };
}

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
 The workflow file's path in the repository, which is where a baseline candidate's own copy is read.
 */
export const WORKFLOW_FILE_PATH = '.github/workflows/forbidden-strings.yml';

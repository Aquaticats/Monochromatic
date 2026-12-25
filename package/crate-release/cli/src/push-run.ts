import { join } from 'node:path';

import {
  buildCommitRequest,
  type CommitFile,
  isStaleHeadRefusal,
  parseCommitResponse,
} from './commit-request.ts';
import {
  failureExitCode,
  ghProgram,
  gitProgram,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import type { PushOptions } from './push-options.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import { buildGraphqlInputArguments } from './service-arguments.ts';

/**
 Runs one program call to completion and reports how it ended.
 */
export type PushRunner = (call: ProgramCall) => Promise<ProgramResult>;

/**
 Records the commit GitHub created, so the workflow can hand its object name to the publish job.
 */
export type CommitRecorder = (input: { readonly oid: string }) => Promise<void>;

/**
 Name of the request file inside the scratch directory.
 */
export const requestFileName = 'crate-release-commit-request.json';

/**
 Arguments of the `git` call that lists the head commit and its parents.
 */
export const headParentsArguments: readonly string[] = [
  'rev-list',
  '--parents',
  '--max-count=1',
  'HEAD',
];

/**
 Arguments of the `git` call that prints the subject of the head commit.
 */
export const headSubjectArguments: readonly string[] = [
  'log',
  '--max-count=1',
  '--format=%s',
  'HEAD',
];

/**
 Arguments of the `git` call that lists, NUL-separated, the files the head commit changes.
 */
export const headPathsArguments: readonly string[] = [
  'diff-tree',
  '-z',
  '--no-commit-id',
  '--name-only',
  '-r',
  'HEAD',
];

/**
 Run one `git` call in the checkout and return what it printed.

 @param options - validated push options

 @param run - runs a program call and reports its status and output

 @param args - arguments after `git`

 @returns standard output of the call

 @throws CrateReleaseError naming the call, its status and its error text when `git` fails

 @example
 ```ts
 await askGit({ options, run, args: ['rev-parse', 'HEAD'] });
 ```
 */
async function askGit({
  options,
  run,
  args,
}: {
  readonly options: PushOptions;
  readonly run: PushRunner;
  readonly args: readonly string[];
}): Promise<string> {
  /**
   How `git` ended.
   */
  const result = await run({
    program: gitProgram,
    args,
    cwd: options.root
  });
  if (result.status !== 0)
    throw new CrateReleaseError(
      `git ${args.join(' ')} failed with status ${String(result.status)} in ${options.root}: ${result.stderr
        .trim()}`,
    );
  return result.stdout;
}

/**
 Read what the head commit of a checkout is: its parent, its subject and the files it changes.

 @param options - validated push options

 @param run - runs a program call and reports its status and output

 @returns the full object name of the parent, the subject, and the changed paths

 @throws CrateReleaseError when `git` fails, or the head is not a single-parent commit that changes a file

 @example
 ```ts
 await readHeadCommit({ options, run });
 ```
 */
async function readHeadCommit({
  options,
  run,
}: {
  readonly options: PushOptions;
  readonly run: PushRunner;
}): Promise<{
  readonly parent: string;
  readonly headline: string;
  readonly paths: readonly string[];
}> {
  /**
   The head's own name, then its parents' names.
   */
  const [, ...parentNames] = (await askGit({
    options,
    run,
    args: headParentsArguments
  })).trim()
    .split(' ');
  if (parentNames.length !== 1)
    throw new CrateReleaseError(
      `The head commit must have exactly one parent, the commit that was checked out, but it has ${String(parentNames.length)}.`,
    );
  /**
   The subject followed by the line break that ends the line.
   */
  const subject = await askGit({
    options,
    run,
    args: headSubjectArguments
  });
  /**
   The changed paths, without the empty text after the last NUL.
   */
  const changed = (await askGit({
    options,
    run,
    args: headPathsArguments
  })).split('\0')
    .filter(function isPath(path) {
      return path !== '';
    });
  if (changed.length === 0)
    throw new CrateReleaseError('The head commit changes no file, so there is nothing to push.');
  return {
    parent: parentNames[0] ?? '',
    headline: subject.endsWith('\n') ? subject.slice(
      0,
      -1
    ) : subject,
    paths: changed,
  };
}

/**
 Put the release commit of a checkout on a release branch through the GraphQL API, so GitHub signs it.

 A branch that requires signed commits refuses the unsigned commit that `git push` would send from a runner, and the
 default branch, which the bump reaches by a merge, requires them. The commit is rebuilt on the commit that was checked
 out, from the head commit's subject and the whole contents of the files it changes. The release branch starts at that
 commit and only this release writes to it, so GitHub refusing the expected head means something else wrote there:
 nothing is sent again, and the release is dispatched anew.

 @param options - validated push options

 @param run - runs a program call and reports its status and output

 @param readBytes - reads a file by absolute path

 @param writeText - writes a file by absolute path

 @param print - prints one line

 @param recordCommit - records the created commit's object name when a caller needs it

 @returns zero when the commit was created, the failure status when GitHub refused it

 @throws CrateReleaseError when the head commit cannot be read

 @example
 ```ts
 await pushRelease({ options, run, readBytes, writeText, print: console.log });
 ```
 */
export async function pushRelease({
  options,
  run,
  readBytes,
  writeText,
  print,
  recordCommit,
}: {
  readonly options: PushOptions;
  readonly run: PushRunner;
  readonly readBytes: (path: string) => Promise<Uint8Array>;
  readonly writeText: (input: {
    readonly path: string;
    readonly text: string
  }) => Promise<void>;
  readonly print: (line: string) => void;
  readonly recordCommit?: CommitRecorder;
}): Promise<number> {
  /**
   What the head commit is and changes.
   */
  const head = await readHeadCommit({
    options,
    run
  });
  /**
   The changed files with their contents.
   */
  const files: readonly CommitFile[] = await Promise.all(head.paths
    .map(async function readFileOf(path) {
      return {
        path,
        contents: await readBytes(join(
          options.root,
          path
        )),
      };
    }));
  /**
   Absolute path of the request file.
   */
  const requestFile = join(
    options.scratchDirectory,
    requestFileName
  );
  await writeText({
    path: requestFile,
    text: buildCommitRequest({
      repo: options.repo,
      branch: options.branch,
      expectedHeadOid: head.parent,
      headline: head.headline,
      files,
    }),
  });
  print(`base ${head.parent}; files: ${head.paths
    .join(', ')}`);
  print(`sending ${JSON.stringify(head.headline)} to ${options.repo}@${options.branch} on top of ${head.parent}`);
  /**
   How `gh` ended.
   */
  const result = await run({
    program: ghProgram,
    args: buildGraphqlInputArguments(requestFile),
    cwd: options.root
  });
  /**
   The created commit, or why there is none.
   */
  const created = parseCommitResponse(result.stdout);
  if (created.found) {
    await recordCommit?.({
      oid: created.value
        .oid,
    });
    print(`PUSHED ${created.value
      .oid} ${created.value
        .url}`);
    return 0;
  }
  if (isStaleHeadRefusal({
    body: result.stdout,
    expectedHeadOid: head.parent,
  })) {
    print(
      `PUSH REFUSED: ${options.branch} is no longer at ${head.parent}, the commit named for this release: something else wrote to it (${created.reason}). Nothing was pushed: dispatch the release again.`,
    );
    return failureExitCode;
  }
  print(`PUSH REFUSED: ${created.reason}`);
  print(
    `Nothing was pushed. gh exited ${String(result.status)}${
      result.stderr
        .trim()
        === '' ? '' : `: ${result.stderr
          .trim()}`
    }`,
  );
  return failureExitCode;
}

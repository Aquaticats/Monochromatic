/**
 Says whether this package's committed bundle is what its own build writes.

 Claude Code starts `bundle/node/index.mjs` at every Bash call of a session and pipes each command's output through
 `bundle/node/filter.mjs`, both straight from the checkout, so the committed bundle is the code every session on this machine runs.
 A merge that changes the sources and not the bundle leaves every session running code older than the source beside it, and nothing
 said so: `file-enforcer check` renders text and TOML and runs no bundler
 (`package/claude-code-plugin/guardrail/README.md`, "Why the bundle drifted"), and the Pi driver's refresh rebuilds only the built
 files Pi loads, which Git ignores.

 The package's `check:bundle` task runs its own `build:js:node` task and then this program, which asks Git which tracked file under
 `bundle/node/` the build changed. Each such path is printed with the digest the commit holds and the digest the build writes,
 because one minified line of a bundle is tens of kilobytes and a reader cannot see a byte move in it.

 @module
 */

import { execFile, } from 'node:child_process';
import { createHash, } from 'node:crypto';
import {
  access,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';
import {
  stderr,
  stdout,
} from 'node:process';
import { promisify, } from 'node:util';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`;
 see `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Git, with the same specialization.
 */
const execFileAsync = promisifyExecFile(execFile,);

//region Constants

/**
 The package folder, which is the folder the task starts this program in and the folder its bundle sits below.
 */
const PACKAGE_FOLDER: string = dirname(import.meta.dirname,);

/**
 The parts, below the package folder, of the folder whose committed files are judged.
 */
const BUILT_FOLDER_PARTS: readonly string[] = [
  'bundle',
  'node',
];

/**
 The judged folder, absolute.
 */
const BUILT_FOLDER: string = join(
  PACKAGE_FOLDER,
  ...BUILT_FOLDER_PARTS,
);

/**
 The name that marks the folder a checkout starts at, which is a folder in the main checkout and a file in a worktree made from it.

 A Git command of this repository must run at that folder: the wrapper's `require-root` policy refuses every question asked below it,
 and this program is started in the package's own folder
 (`doc/troubleshooting/cli-git-require-root-refuses-a-tools-git-question.md`).
 */
const CHECKOUT_MARKER: string = '.git';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE: string = 'ENOENT';

/**
 The hash a digest line is taken with.
 */
const DIGEST_ALGORITHM: string = 'sha256';

/**
 The words for a build that emitted a file no commit holds, which is one half of the drift this check exists for.
 */
const NO_SUCH_FILE_IN_THE_COMMIT: string = 'the commit holds no such file';

/**
 Digits of a digest a line prints, which is what a record of this repository quotes when it names a bundle.
 */
const DIGEST_DIGITS_SHOWN: number = 12;

/**
 The separator `git status --porcelain=v1 -z` puts after each path: no path holds it, so a path needs no unquoting and no trimming.
 */
const PORCELAIN_PATH_SEPARATOR: string = '\0';

/**
 Length of the two status letters and the single blank `git status --porcelain=v1` puts before a path.
 */
const PORCELAIN_ENTRY_PREFIX_LENGTH: number = 3;

//endregion Constants

//region What one file's disagreement is

/**
 One file under the judged folder whose bytes the commit and the build disagree about.
 */
export type BuiltFileThatDiffers = {
  /**
   The file's path, below the checkout root, which is how Git names it.
   */
  readonly path: string;

  /**
   The bytes the commit holds, as a digest or as the words for a file the commit holds none of.
   */
  readonly committedDigest: string;

  /**
   The digest of the bytes the build wrote.
   */
  readonly builtDigest: string;
};

/**
 The file is under the judged folder, the commit does not hold what the build writes there, so a session runs code older than its
 source.
 */
export class BuiltBundleDiffersFromItsBuildError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'BuiltBundleDiffersFromItsBuildError';

  /**
   The files the commit and the build disagree about.
   */
  readonly files: readonly BuiltFileThatDiffers[];

  /**
   @param files - the files the commit and the build disagree about
   */
  constructor({ files, }: { readonly files: readonly BuiltFileThatDiffers[] },) {
    super(`the committed bundle is not what this package's build writes, in ${String(files.length,)} files`,);
    this.files = files;
  }
}

//endregion What one file's disagreement is

//region Saying what the check found

/**
 The words one file's disagreement is reported in, naming both digests so a reader can compare them.

 @param file - the file the commit and the build disagree about

 @returns two lines: the path, then the two digests it was judged by

 @example
 ```ts
 const said = linesOfOneFile({ path: 'package/x/bundle/node/index.mjs', committedDigest: '61b678545c01', builtDigest: '9d48f8415d73', },);
 ```
 */
export function linesOfOneFile({ file, }: { readonly file: BuiltFileThatDiffers },): readonly string[] {
  return [
    `  ${file.path}`,
    `    ${DIGEST_ALGORITHM} the commit holds: ${file.committedDigest}`,
    `    ${DIGEST_ALGORITHM} the build writes: ${file.builtDigest}`,
  ];
}

/**
 Every line a person reads when the committed bundle is not what the build writes.

 Every remedy is named: the task that built these files, the fact that they are in the tree already, and the commit that settles it.

 @param files - the files the commit and the build disagree about

 @returns the whole report, one line per statement

 @example
 ```ts
 const report = linesOfTheReport({ files: [{ path: 'package/x/bundle/node/index.mjs', committedDigest: 'the commit holds no such file', builtDigest: '9d48f8415d73', },], });
 ```
 */
export function linesOfTheReport({ files, }: { readonly files: readonly BuiltFileThatDiffers[] },): readonly string[] {
  return [
    'the committed bundle is not what this package\'s build writes:',
    ...files.flatMap(function linesOfAFile(file: BuiltFileThatDiffers,): readonly string[] {
      return linesOfOneFile({ file, },);
    },),
    'Every Bash call of every session on this machine runs the committed file, so such a session runs code older than the source beside it.',
    'This check ran the package\'s own build before it judged the folder, so those files now hold what the build writes, and committing them settles it.',
  ];
}

/**
 The lines the check prints when the committed bundle is what the build writes.

 @param belowTheRoot - the judged folder's path below the checkout root

 @returns one line naming the folder and the fact that nothing under it moved

 @example
 ```ts
 const lines = linesOfTheAgreement({ belowTheRoot: 'package/x/bundle/node', });
 ```
 */
export function linesOfTheAgreement({ belowTheRoot, }: { readonly belowTheRoot: string },): readonly string[] {
  return [`the committed bundle is what this package's build writes: no file under ${belowTheRoot} differs from the commit`];
}

//endregion Saying what the check found

//region Reading the filesystem and the checkout

/**
 Reads the code a failure carries.

 @param error - what was caught

 @returns the code, or empty text when the failure carries none

 @example
 ```ts
 const code = errorCodeOf({ code: 'ENOENT', },);
 ```
 */
export function errorCodeOf(error: unknown,): string {
  if (((typeof error) !== 'object') || (error === null)
    || (!('code' in error))) {
    return '';
  }
  return ((typeof error.code) === 'string') ? error.code : '';
}

/**
 Says whether a path is there, without reading it.

 @param path - the path to look for

 @returns whether it is there

 @throws whatever the operating system answered that is not a missing path

 @example
 ```ts
 const there = await isThere('/repo/.git');
 ```
 */
async function isThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return false;
    }
    throw error;
  }
}

/**
 Finds the nearest folder that marks itself as a checkout, or the one above it, and so on to the filesystem root.

 Each step is one folder nearer the root, so this walks a path's length of folders and no more.

 @param folder - the folder being looked at

 @param from - the folder the program was started in, for the message

 @returns the nearest folder holding {@link CHECKOUT_MARKER}

 @throws Error when no folder up to the filesystem root holds one

 @example
 ```ts
 const marked = await markedFolderOf({ folder: '/repo/package/x', from: '/repo/package/x', });
 ```
 */
export async function markedFolderOf({
  folder,
  from,
}: {
  readonly folder: string;
  readonly from: string;
},): Promise<string> {
  if (await isThere(join(
    folder,
    CHECKOUT_MARKER,
  ),)) {
    return folder;
  }
  /**
   The folder one step nearer the filesystem root.
   */
  const above = dirname(folder,);
  if (above === folder) {
    throw new Error(
      `no folder from ${from} up to ${folder} holds a ${CHECKOUT_MARKER}, so which checkout holds this package's bundle cannot be read. Run the check from inside the checkout.`,
    );
  }
  return markedFolderOf({
    folder: above,
    from,
  },);
}

/**
 Reads the answer of one Git command, run where this repository's Git wrapper allows it.

 @param root - the checkout root, which the wrapper requires the command's working folder to be

 @param args - the command's words, after `git`

 The blobs this check reads are the two committed bundles, 206,294 and 44,947 bytes when it was written, so `execFile`'s own
 default bound of one mebibyte holds each answer and no bound is asked for here.

 @returns what Git wrote on standard output

 @throws Error when Git ends with a nonzero status

 @example
 ```ts
 const status = await gitAnswerAt({ root: '/repo', args: ['status', '--porcelain=v1', '-z',], });
 ```
 */
export async function gitAnswerAt({
  root,
  args,
}: {
  readonly root: string;
  readonly args: readonly string[];
},): Promise<string> {
  /**
   The whole answer, which is a status list or one blob of a bundle.
   */
  const answer = await execFileAsync(
    'git',
    [
      '-C',
      root,
      ...args,
    ],
    { cwd: root, },
  );
  return answer.stdout;
}

/**
 Reads which files under the judged folder the commit and the working tree disagree about.

 An untracked file is read too: a build that emits a file no commit holds is the same drift in another shape.

 @param root - the checkout root

 @param belowTheRoot - the judged folder's path below the root

 @returns every such path, below the root, in Git's order

 @throws Error when Git ends with a nonzero status

 @example
 ```ts
 const names = await namesOfBuiltFilesTheBuildChanged({ root: '/repo', belowTheRoot: 'package/x/bundle/node', });
 ```
 */
export async function namesOfBuiltFilesTheBuildChanged({
  root,
  belowTheRoot,
}: {
  readonly root: string;
  readonly belowTheRoot: string;
},): Promise<readonly string[]> {
  /**
   One entry per such file, each holding a two-letter status, a blank and the path, with NUL after the path.
   */
  const status = await gitAnswerAt({
    root,
    args: [
      'status',
      '--porcelain=v1',
      '-z',
      '--untracked-files=all',
      '--no-renames',
      '--',
      belowTheRoot,
    ],
  },);
  return status.split(PORCELAIN_PATH_SEPARATOR,)
    .filter(function namesAFile(entry: string,): boolean {
      return entry.length > PORCELAIN_ENTRY_PREFIX_LENGTH;
    },)
    .map(function pathOfEntry(entry: string,): string {
      return entry.slice(PORCELAIN_ENTRY_PREFIX_LENGTH,);
    },);
}

/**
 Digests text the way a record of a bundle names it.

 @param text - the file's whole text, read as UTF-8

 @returns the digest's first {@link DIGEST_DIGITS_SHOWN} digits

 @example
 ```ts
 const digest = digestOf({ text: 'export {};\n', });
 ```
 */
export function digestOf({ text, }: { readonly text: string },): string {
  return createHash(DIGEST_ALGORITHM,)
    .update(text,)
    .digest('hex',)
    .slice(
    0,
    DIGEST_DIGITS_SHOWN,
    );
}

/**
 Digests the bytes a commit holds for one file.

 @param root - the checkout root

 @param path - the file's path below the root

 @returns the digest the commit holds, or the words for a file the commit holds none of

 @throws Error when Git ends with a nonzero status for a reason other than a blob no commit holds

 @example
 ```ts
 const committed = await committedCopyOf({ root: '/repo', path: 'package/x/bundle/node/index.mjs', });
 ```
 */
export async function committedCopyOf({
  root,
  path,
}: {
  readonly root: string;
  readonly path: string;
},): Promise<string> {
  try {
    return digestOf({ text: await gitAnswerAt({
      root,
      args: [
        'cat-file',
        'blob',
        `HEAD:${path}`,
      ],
    },), },);
  }
  catch (error) {
    // A file the build writes and no commit holds is half of what this check exists for, and Git answers it with a nonzero status
    // rather than with an empty answer. The status list was read first, so a root Git cannot read has already stopped the run.
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      throw error;
    }
    return NO_SUCH_FILE_IN_THE_COMMIT;
  }
}

//endregion Reading the filesystem and the checkout

//region The check

/**
 Says whether the committed bundle is what this package's build writes.

 @returns the lines to print, and whether the commit agrees with the build

 @throws Error when the checkout or Git cannot be read

 @example
 ```ts
 const answer = await checkTheCommittedBundle();
 process.exitCode = answer.agrees ? 0 : 1;
 ```
 */
export async function checkTheCommittedBundle(): Promise<{
  readonly agrees: boolean;
  readonly lines: readonly string[];
}> {
  /**
   The checkout the package's bundle is committed in.
   */
  const root = await markedFolderOf({
    folder: resolve(PACKAGE_FOLDER,),
    from: PACKAGE_FOLDER,
  },);
  /**
   The judged folder's path below the root, which is how Git names it.
   */
  const belowTheRoot = relative(
    root,
    BUILT_FOLDER,
  );
  /**
   The files the build changed, each of which the commit therefore does not hold as the build writes it.
   */
  const names = await namesOfBuiltFilesTheBuildChanged({
    root,
    belowTheRoot,
  },);
  if (names.length === 0) {
    return {
      agrees: true,
      lines: linesOfTheAgreement({ belowTheRoot, },),
    };
  }
  return {
    agrees: false,
    lines: linesOfTheReport({
      files: await Promise.all(names.map(async function judged(path: string,): Promise<BuiltFileThatDiffers> {
        return {
          path,
          committedDigest: await committedCopyOf({
            root,
            path,
          },),
          builtDigest: digestOf({ text: await readFile(
            join(
              root,
              path,
            ),
            'utf8',
          ), },),
        };
      },),),
    },),
  };
}

/**
 The status this check leaves when the committed bundle is not what the build writes, which is what makes a task that runs it stop.
 */
const DISAGREEMENT_STATUS = 1;

/**
 Runs the check against the tree, prints what it found, and answers the status a task that ran it should leave.

 This module is started through the `check:bundle` task's own `node --input-type=module-typescript -e` script rather than as a program
 with a top-level `await`, because this package's `src` holding a third such file makes the TypeScript 7.1.0-beta API server behind
 Oxlint's semantic bridge panic reliably, which stops `lint:oxlint`
 (`doc/troubleshooting/typescript-7-config-registry-nil-panic.md`). Remove that shape when the panic no longer reproduces.

 @returns the status to leave: 0 when the commit and the build agree, {@link DISAGREEMENT_STATUS} when they do not

 @throws Error when the checkout or Git cannot be read

 @example
 ```ts
 process.exitCode = await runTheCheck();
 ```
 */
export async function runTheCheck(): Promise<number> {
  /**
   What the check answered.
   */
  const answer = await checkTheCommittedBundle();
  /**
   The answer as printed, one statement per line.
   */
  const report = answer.lines
    .join('\n',);
  if (answer.agrees) {
    stdout.write(`${report}\n`,);
    return 0;
  }
  stderr.write(`${report}\n`,);
  return DISAGREEMENT_STATUS;
}

//endregion The check

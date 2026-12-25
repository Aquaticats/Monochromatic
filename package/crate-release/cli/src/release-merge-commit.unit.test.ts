import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  gitProgram,
  releaseMergeAttempts,
  scratchSegments,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import captured from './fixture/gh-answers-about-release-branches.json' with { type: 'json' };
import {
  commitRequestFileName,
  mergeBranchInto,
  treeRequestFileName,
} from './release-merge-commit.ts';
import {
  type ProgramCall,
  type ProgramResult,
  spawnProgram,
} from './run-program.ts';
import {
  answered,
  compared,
  refAt,
  succeeded,
} from './stand-in-runner.ts';

/**
 Owner-only mode of the scratch folder the fixtures live in.
 */
const privateDirectoryMode = 0o700;

/**
 The manifest the fixture's crate holds at each version.

 @param version - version the manifest names

 @returns the manifest text, with lines a shell or an argument list would damage
 */
function manifest(version: string): string {
  return `[package]\nname = "a"\nversion = "${version}"\ndescription = "quotes \\" and $dollars and a tab\\t, and ünïcode"\n`;
}

/**
 A repository with a release branch: a base commit, the version bump on top of it, and a default branch that moved.
 */
type Repository = {
  readonly root: string;
  readonly scratch: string;
  readonly bump: string;
  readonly mainHead: string;
  /**
   The tree a merge of the two has, as Git computes it.
   */
  readonly mergedTree: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Run Git in a fixture repository and hand back what it printed.

 @param root - the repository

 @param args - arguments after `git`

 @returns the trimmed standard output
 */
async function git(
  root: string,
  ...args: readonly string[]
): Promise<string> {
  const result = await spawnProgram({
    program: gitProgram,
    args,
    cwd: root,
    capture: true,
  });
  if ((result.status !== 0) && (args[0] !== 'merge-tree'))
    throw new Error(`git ${args.join(' ')}: ${result.stderr}`);
  return result.stdout
    .trim();
}

/**
 Commit one file of a fixture repository.

 @param root - the repository

 @param path - file, relative to the repository

 @param text - its new content

 @returns the commit
 */
async function commitFile(
  root: string,
  path: string,
  text: string,
): Promise<string> {
  await writeFile(
    join(
      root,
      path,
    ),
    text,
  );
  await git(root, 'add', '--', path);
  await git(root, 'commit', '--quiet', '--message', path, '--', path);
  return await git(root, 'rev-parse', 'HEAD');
}

/**
 Make the fixture repository.

 @param mainChange - the file the default branch changes after the named commit, and its new text

 @returns the repository, which removes itself when disposed
 */
async function repository(mainChange: {
  readonly path: string;
  readonly text: string;
}): Promise<Repository> {
  const parent = join(
    homedir(),
    ...scratchSegments,
  );
  await mkdir(
    parent,
    {
      recursive: true,
      mode: privateDirectoryMode,
    },
  );
  const directory = await usingTempDirectory({
    parent,
    prefix: 'crate-release-merge-',
    canonicalize: true,
  });
  const root = join(
    directory.path,
    'repository',
  );
  const scratch = join(
    directory.path,
    'scratch',
  );
  await mkdir(root);
  await mkdir(scratch);
  await git(root, 'init', '--quiet', '--initial-branch=main');
  await git(root, 'config', 'user.name', 'Example Author');
  await git(root, 'config', 'user.email', 'author@example.invalid');
  await git(root, 'config', 'commit.gpgsign', 'false');
  await git(root, 'config', 'core.hooksPath', '/dev/null');
  // The merge fetches the branch head from origin, which here is the repository itself.
  await git(root, 'remote', 'add', 'origin', root);
  await commitFile(root, 'Cargo.toml', manifest('0.1.0'));
  await git(root, 'switch', '--quiet', '--create', 'release');
  const bump = await commitFile(root, 'Cargo.toml', manifest('0.1.1'));
  await git(root, 'switch', '--quiet', 'main');
  const mainHead = await commitFile(root, mainChange.path, mainChange.text);
  return {
    root,
    scratch,
    bump,
    mainHead,
    mergedTree: (await git(root, 'merge-tree', '--write-tree', `--merge-base=${bump}^`, mainHead, bump)).split('\n')[0] ?? '',
    [Symbol.asyncDispose]: async function dispose() {
      await directory[Symbol.asyncDispose]();
    },
  };
}

/**
 What a test changes about GitHub's answers.
 */
type GitHub = {
  /**
   Where the default branch is at each read of it, the last one repeating.
   */
  readonly heads?: readonly string[];
  readonly compare?: 'ahead' | 'diverged';
  readonly treeSha?: string;
  /**
   The tree of each tree request in turn, when it differs between attempts.
   */
  readonly nextTree?: () => string;
  readonly commit?: { readonly sha: string; readonly verification: { readonly verified: boolean } };
  /**
   Answers of the updates of the branch, the last one repeating.
   */
  readonly updates?: readonly ProgramResult[];
};

/**
 What GitHub answers when a branch moved on, as it answered on a throwaway branch.
 */
const movedOn: ProgramResult = {
  status: 1,
  stdout: JSON.stringify(captured.refNotFastForward),
  stderr: captured.refNotFastForwardErrorText,
};

/**
 Merge the fixture's bump into its default branch, with real Git and a stand-in for GitHub.

 @param at - the fixture repository

 @param github - what GitHub answers

 @returns whether it merged, the calls of `gh`, the request bodies and the printed lines
 */
async function merge(
  at: Repository,
  github: GitHub = {},
): Promise<{
  readonly merged: boolean;
  readonly calls: readonly string[];
  readonly bodies: readonly unknown[];
  readonly lines: string;
}> {
  const calls: string[] = [];
  const bodies: unknown[] = [];
  const lines: string[] = [];
  let reads = 0;
  let updates = 0;
  async function run(call: ProgramCall): Promise<ProgramResult> {
    if (call.program === gitProgram)
      return await spawnProgram({
        ...call,
        capture: true,
      });
    const said = call.args
      .join(' ');
    calls.push(said);
    if (said.includes('git/ref/heads/main')) {
      const heads = github.heads ?? [at.mainHead];
      reads += 1;
      return refAt(heads[Math.min(reads, heads.length) - 1] ?? '');
    }
    if (said.includes('/compare/'))
      return compared({
        status: github.compare ?? 'diverged',
        files: [],
      });
    const input = call.args
      .find(function isInput(argument) {
        return argument.startsWith('--input=');
      });
    if (input !== undefined) {
      bodies.push(JSON.parse(await readFile(input.slice('--input='.length), 'utf8')));
      return said.includes('/git/trees ')
        ? answered({ sha: github.treeSha ?? github.nextTree?.() ?? at.mergedTree })
        : answered(github.commit ?? captured.commitByJobToken);
    }
    if (said.includes('--method=PATCH')) {
      const answers = github.updates ?? [succeeded(JSON.stringify(captured.refUpdated))];
      updates += 1;
      return answers[Math.min(updates, answers.length) - 1] ?? movedOn;
    }
    throw new Error(`The stand-in has no answer for: ${said}`);
  }
  const merged = await mergeBranchInto({
    access: {
      root: at.root,
      repo: 'o/r',
      run,
    },
    base: 'main',
    head: at.bump,
    message: 'Merge a release',
    scratchDirectory: at.scratch,
    print: function record(line) {
      lines.push(line);
    },
  });
  return {
    merged,
    calls,
    bodies,
    lines: lines.join('\n'),
  };
}

/**
 The calls that move a branch.

 @param calls - every call of `gh`

 @returns the updates
 */
function updatesOf(calls: readonly string[]): readonly string[] {
  return calls.filter(function moves(call) {
    return call.includes('--method=PATCH');
  });
}

/**
 Merge while the default branch moves from the fixture's head to a later commit between the two attempts, and expect the
 second merge to be made on the later one.

 @param at - the fixture repository, whose checkout already holds the later commit

 @param later - the commit the branch moved to

 @param laterTree - the tree a merge into the later commit has
 */
async function assertsSecondAttemptOnTheNewHead({
  at,
  later,
  laterTree,
}: {
  readonly at: Repository;
  readonly later: string;
  readonly laterTree: string;
}): Promise<void> {
  const trees = [at.mergedTree, laterTree];
  let made = 0;
  const { merged, bodies, lines } = await merge(at, {
    heads: [at.mainHead, later],
    nextTree: function treeOfAttempt() {
      made += 1;
      return trees[made - 1] ?? '';
    },
    updates: [movedOn, succeeded(JSON.stringify(captured.refUpdated))],
  });
  expect(merged).toBe(true);
  expect(bodies[3]).toEqual({
    message: 'Merge a release',
    tree: laterTree,
    parents: [later, at.bump],
  });
  expect(lines).toContain(`attempt 1 of ${String(releaseMergeAttempts)}`);
}

/**
 A change of the default branch that leaves the crate's manifest alone.
 */
const elsewhere = {
  path: 'other.txt',
  text: 'unrelated\n',
};

await describe({
  name: '',
  children: [
    describe({
      name: mergeBranchInto.name,
      children: [
        it({
          name: 'makes the merge commit on the default branch from its tree and the bumped files, and moves it there without force',
          fn: async () => {
            await using at = await repository(elsewhere);
            const { merged, calls, bodies, lines } = await merge(at);
            expect(merged).toBe(true);
            expect(bodies).toEqual([
              {
                base_tree: await git(at.root, 'rev-parse', `${at.mainHead}^{tree}`),
                tree: [{
                  path: 'Cargo.toml',
                  mode: '100644',
                  type: 'blob',
                  content: manifest('0.1.1'),
                }],
              },
              {
                message: 'Merge a release',
                tree: at.mergedTree,
                parents: [at.mainHead, at.bump],
              },
            ]);
            expect(updatesOf(calls)).toEqual([
              `api repos/o/r/git/refs/heads/main --method=PATCH --raw-field=sha=${captured.commitByJobToken.sha} --field=force=false`,
            ]);
            expect(lines).toContain('signed by GitHub: true');
            expect(calls.some(function mergesByGitHub(call) {
              return call.includes('/merges');
            })).toBe(false);
          },
        }),
        it({
          name: 'writes each request to a file of the scratch directory, because a lockfile is too long for an argument',
          fn: async () => {
            await using at = await repository(elsewhere);
            const { calls } = await merge(at);
            expect(calls).toContain(`api repos/o/r/git/trees --input=${join(at.scratch, treeRequestFileName)}`);
            expect(calls).toContain(`api repos/o/r/git/commits --input=${join(at.scratch, commitRequestFileName)}`);
          },
        }),
        it({
          name: 'takes a default branch that holds the bump already as merged, and makes nothing',
          fn: async () => {
            await using at = await repository(elsewhere);
            const { merged, bodies, lines } = await merge(at, { compare: 'ahead' });
            expect(merged).toBe(true);
            expect(bodies).toEqual([]);
            expect(lines).toContain('holds');
          },
        }),
        it({
          name: 'merges nothing when the default branch changed the same line, and names the file',
          fn: async () => {
            await using at = await repository({
              path: 'Cargo.toml',
              text: manifest('0.2.0'),
            });
            const { merged, bodies, lines } = await merge(at);
            expect(merged).toBe(false);
            expect(bodies).toEqual([]);
            expect(lines).toContain('conflicts with main');
            expect(lines).toContain('Cargo.toml');
          },
        }),
        it({
          name: 'makes the merge again on the new head when the default branch moved before the update',
          fn: async () => {
            await using at = await repository(elsewhere);
            const later = await commitFile(at.root, 'later.txt', 'later\n');
            const laterTree = (await git(at.root, 'merge-tree', '--write-tree', `--merge-base=${at.bump}^`, later, at.bump))
              .split('\n')[0] ?? '';
            await assertsSecondAttemptOnTheNewHead({
              at,
              later,
              laterTree,
            });
          },
        }),
        it({
          name: 'gives up after its bound of attempts when the default branch moves during each',
          fn: async () => {
            await using at = await repository(elsewhere);
            const { merged, calls, lines } = await merge(at, { updates: [movedOn] });
            expect(merged).toBe(false);
            expect(updatesOf(calls)).toHaveLength(releaseMergeAttempts);
            expect(lines).toContain(`moved during each of ${String(releaseMergeAttempts)} attempts`);
          },
        }),
        it({
          name: 'moves nothing when GitHub did not sign the merge commit, because main takes signed commits only',
          fn: async () => {
            await using at = await repository(elsewhere);
            const { merged, calls, lines } = await merge(at, { commit: captured.commitUnsigned });
            expect(merged).toBe(false);
            expect(updatesOf(calls)).toEqual([]);
            expect(lines).toContain('did not sign');
          },
        }),
        it({
          name: 'refuses a tree of GitHub that is not the merged one, so a file that arrived changed is not merged',
          fn: async () => {
            await using at = await repository(elsewhere);
            let caught: unknown;
            try {
              await merge(at, { treeSha: captured.treeCreated.sha });
            }
            catch (error) {
              caught = error;
            }
            expect(caught).toBeInstanceOf(CrateReleaseError);
            expect(String(caught)).toContain('is not the merged tree');
          },
        }),
        it({
          name: 'reports another refusal of the update with what GitHub said',
          fn: async () => {
            await using at = await repository(elsewhere);
            let caught: unknown;
            try {
              await merge(at, {
                updates: [{
                  status: 1,
                  stdout: '',
                  stderr: 'gh: Resource not accessible by integration (HTTP 403)',
                }],
              });
            }
            catch (error) {
              caught = error;
            }
            expect(caught).toBeInstanceOf(CrateReleaseError);
            expect(String(caught)).toContain('HTTP 403');
          },
        }),
      ],
    }),
  ],
});

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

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
import { assertPinsReleasedVersion } from './release-merge-pins.ts';
import {
  type ProgramCall,
  type ProgramResult,
  spawnProgram,
} from './run-program.ts';
import {
  answered,
  compared,
  refAt,
  standInRunner,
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
async function git({
  root,
  args,
}: {
  readonly root: string;
  readonly args: readonly string[];
}): Promise<string> {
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
async function commitFile({
  root,
  path,
  text,
}: {
  readonly root: string;
  readonly path: string;
  readonly text: string;
}): Promise<string> {
  const target = join(
    root,
    path,
  );
  await mkdir(
    dirname(target),
    { recursive: true },
  );
  await writeFile(
    target,
    text,
  );
  await git({
    root,
    args: ['add', '--', path],
  });
  await git({
    root,
    args: ['commit', '--quiet', '--message', path, '--', path],
  });
  return await git({
    root,
    args: ['rev-parse', 'HEAD'],
  });
}

/**
 Read the tree a merge of the fixture's bump into a commit has, as Git computes it.

 @param at - the repository and its bump

 @param ours - commit merged into

 @returns the tree
 */
async function mergedTreeOf({
  at,
  ours,
}: {
  readonly at: Pick<Repository, 'root' | 'bump'>;
  readonly ours: string;
}): Promise<string> {
  const printed = await git({
    root: at.root,
    args: [
      'merge-tree',
      '--write-tree',
      `--merge-base=${at.bump}^`,
      ours,
      at.bump,
    ],
  });
  const [tree = ''] = printed.split('\n');
  return tree;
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
  await git({ root, args: ['init', '--quiet', '--initial-branch=main'] });
  await git({ root, args: ['config', 'user.name', 'Example Author'] });
  await git({ root, args: ['config', 'user.email', 'author@example.invalid'] });
  await git({ root, args: ['config', 'commit.gpgsign', 'false'] });
  await git({ root, args: ['config', 'core.hooksPath', '/dev/null'] });
  // The merge fetches the branch head from origin, which here is the repository itself.
  await git({ root, args: ['remote', 'add', 'origin', root] });
  await commitFile({
    root,
    path: 'Cargo.toml',
    text: manifest('0.1.0'),
  });
  await git({ root, args: ['switch', '--quiet', '--create', 'release'] });
  const bump = await commitFile({
    root,
    path: 'Cargo.toml',
    text: manifest('0.1.1'),
  });
  await git({ root, args: ['switch', '--quiet', 'main'] });
  const mainHead = await commitFile({
    root,
    ...mainChange,
  });
  return {
    root,
    scratch,
    bump,
    mainHead,
    mergedTree: await mergedTreeOf({
      at: {
        root,
        bump,
      },
      ours: mainHead,
    }),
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
  readonly trees?: readonly string[];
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
 Read the request body a `gh api` call names as its input.

 @param args - arguments of the call

 @returns the parsed body, or a miss for a call that sends none
 */
async function requestBody(args: readonly string[]): Promise<{ readonly body?: unknown }> {
  const input = args.find(function isInput(argument) {
    return argument.startsWith('--input=');
  });
  if (input === undefined)
    return {};
  const path = input.slice('--input='.length);
  const text = await readFile(
    path,
    'utf8',
  );
  return { body: JSON.parse(text) as unknown };
}

/**
 Merge the fixture's bump into its default branch, with real Git and a stand-in for GitHub.

 @param at - the fixture repository

 @param github - what GitHub answers

 @returns whether it merged, the calls of `gh`, the request bodies and the printed lines
 */
async function merge({
  at,
  github = {},
}: {
  readonly at: Repository;
  readonly github?: GitHub;
}): Promise<{
  readonly merged: boolean;
  readonly calls: readonly string[];
  readonly bodies: readonly unknown[];
  readonly lines: string;
}> {
  const trees = github.trees ?? [github.treeSha ?? at.mergedTree];
  const stand = standInRunner([
    {
      when: 'git/ref/heads/main',
      answers: (github.heads ?? [at.mainHead]).map(function headAnswer(head) {
        return refAt(head);
      }),
    },
    {
      when: '/compare/',
      answers: [compared({
        status: github.compare ?? 'diverged',
        files: [],
      })],
    },
    {
      when: '/git/trees ',
      answers: trees.map(function created(sha) {
        return answered({ sha });
      }),
    },
    {
      when: '/git/commits ',
      answers: [answered(github.commit ?? captured.commitByJobToken)],
    },
    {
      when: '--method=PATCH',
      answers: github.updates ?? [succeeded(JSON.stringify(captured.refUpdated))],
    },
  ]);
  const bodies: unknown[] = [];
  const lines: string[] = [];
  async function run(call: ProgramCall): Promise<ProgramResult> {
    if (call.program === gitProgram)
      return await spawnProgram({
        ...call,
        capture: true,
      });
    const sent = await requestBody(call.args);
    if ('body' in sent)
      bodies.push(sent.body);
    return await stand.run(call);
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
    checkMergedTree: async function pinsTheReleasedVersion(tree) {
      await assertPinsReleasedVersion({
        access: {
          root: at.root,
          repo: 'o/r',
          run,
        },
        tree,
        crate: 'a',
        version: '0.1.1',
      });
    },
    print: function record(line) {
      lines.push(line);
    },
  });
  return {
    merged,
    calls: stand.calls,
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
 Run a merge that must throw and hand back what it threw.

 @param at - the fixture repository

 @param github - what GitHub answers

 @returns the thrown value, or undefined when nothing was thrown
 */
async function thrownByMerge({
  at,
  github,
}: {
  readonly at: Repository;
  readonly github: GitHub;
}): Promise<unknown> {
  try {
    await merge({
      at,
      github,
    });
  }
  catch (error) {
    return error;
  }
  return undefined;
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
            const { merged, calls, bodies, lines } = await merge({ at });
            expect(merged).toBe(true);
            expect(bodies).toEqual([
              {
                base_tree: await git({
                  root: at.root,
                  args: ['rev-parse', `${at.mainHead}^{tree}`],
                }),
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
              `gh api repos/o/r/git/refs/heads/main --method=PATCH --raw-field=sha=${captured.commitByJobToken.sha} --field=force=false`,
            ]);
            expect(lines).toContain('signed by GitHub: true');
            expect(calls.some(function mergesByGitHub(call) {
              return call.includes('/merges');
            })).toBe(false);
          },
        }),
        it({
          name: 'merges into a default branch that changed another part of the crate manifest meanwhile, and keeps both changes',
          fn: async () => {
            const dependencies = '\n[dependencies]\nlater = "1"\n';
            await using at = await repository({
              path: 'Cargo.toml',
              text: `${manifest('0.1.0')}${dependencies}`,
            });
            const { merged, bodies } = await merge({ at });
            expect(merged).toBe(true);
            expect(bodies[0]).toEqual({
              base_tree: await git({
                root: at.root,
                args: ['rev-parse', `${at.mainHead}^{tree}`],
              }),
              tree: [{
                path: 'Cargo.toml',
                mode: '100644',
                type: 'blob',
                content: `${manifest('0.1.1')}${dependencies}`,
              }],
            });
          },
        }),
        ...[
          {
            name: 'an inline table',
            path: 'dependent/Cargo.toml',
            text: '[dependencies]\na = { path = "..", version = "=0.1.0" }\n',
          },
          {
            name: 'a table of its own, deep in the tree',
            path: 'package/b/cli/Cargo.toml',
            text: '[dependencies.a]\npath = "../../.."\nversion = "=0.1.0"\n',
          },
        ].map(function pinsTheOldVersion({
          name,
          path,
          text,
        }) {
          return it({
            name: `merges nothing when the default branch gained a dependent that pins the crate to another version in ${name}, and names the manifest`,
            fn: async () => {
              await using at = await repository({
                path,
                text,
              });
              const caught = await thrownByMerge({
                at,
                github: {},
              });
              expect(caught).toBeInstanceOf(CrateReleaseError);
              expect(String(caught)).toContain(path);
              expect(String(caught)).toContain('"=0.1.1"');
            },
          });
        }),
        ...[
          {
            name: 'a dependent that pins the released version',
            path: 'dependent/Cargo.toml',
            text: '[dependencies]\na = { path = "..", version = "=0.1.1" }\n',
          },
          {
            name: 'a dependent that takes the old version from the registry, without a path',
            path: 'dependent/Cargo.toml',
            text: '[dependencies]\na = { version = "=0.1.0" }\n',
          },
          {
            name: 'a fixture manifest, which is built by no one',
            path: 'package/b/fixtures/broken/Cargo.toml',
            text: '[dependencies]\na = { path = "..", version = "=0.1.0" }\n',
          },
        ].map(function resolves({
          name,
          path,
          text,
        }) {
          return it({
            name: `merges beside ${name}`,
            fn: async () => {
              await using at = await repository({
                path,
                text,
              });
              const { merged } = await merge({ at });
              expect(merged).toBe(true);
            },
          });
        }),
        it({
          name: 'writes each request to a file of the scratch directory, because a lockfile is too long for an argument',
          fn: async () => {
            await using at = await repository(elsewhere);
            const { calls } = await merge({ at });
            expect(calls).toContain(`gh api repos/o/r/git/trees --input=${join(at.scratch, treeRequestFileName)}`);
            expect(calls).toContain(`gh api repos/o/r/git/commits --input=${join(at.scratch, commitRequestFileName)}`);
          },
        }),
        it({
          name: 'takes a default branch that holds the bump already as merged, and makes nothing',
          fn: async () => {
            await using at = await repository(elsewhere);
            const { merged, bodies, lines } = await merge({
              at,
              github: { compare: 'ahead' },
            });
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
            const { merged, bodies, lines } = await merge({ at });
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
            const later = await commitFile({
              root: at.root,
              path: 'later.txt',
              text: 'later\n',
            });
            const laterTree = await mergedTreeOf({
              at,
              ours: later,
            });
            const { merged, bodies, lines } = await merge({
              at,
              github: {
                heads: [at.mainHead, later],
                trees: [at.mergedTree, laterTree],
                updates: [movedOn, succeeded(JSON.stringify(captured.refUpdated))],
              },
            });
            expect(merged).toBe(true);
            expect(laterTree).not.toBe(at.mergedTree);
            expect(bodies[3]).toEqual({
              message: 'Merge a release',
              tree: laterTree,
              parents: [later, at.bump],
            });
            expect(lines).toContain(`attempt 1 of ${String(releaseMergeAttempts)}`);
          },
        }),
        it({
          name: 'gives up after its bound of attempts when the default branch moves during each',
          fn: async () => {
            await using at = await repository(elsewhere);
            const { merged, calls, lines } = await merge({
              at,
              github: { updates: [movedOn] },
            });
            expect(merged).toBe(false);
            expect(updatesOf(calls)).toHaveLength(releaseMergeAttempts);
            expect(lines).toContain(`moved during each of ${String(releaseMergeAttempts)} attempts`);
          },
        }),
        it({
          name: 'moves nothing when GitHub did not sign the merge commit, because main takes signed commits only',
          fn: async () => {
            await using at = await repository(elsewhere);
            const { merged, calls, lines } = await merge({
              at,
              github: { commit: captured.commitUnsigned },
            });
            expect(merged).toBe(false);
            expect(updatesOf(calls)).toEqual([]);
            expect(lines).toContain('did not sign');
          },
        }),
        it({
          name: 'refuses a tree of GitHub that is not the merged one, so a file that arrived changed is not merged',
          fn: async () => {
            await using at = await repository(elsewhere);
            const caught = await thrownByMerge({
              at,
              github: { treeSha: captured.treeCreated.sha },
            });
            expect(caught).toBeInstanceOf(CrateReleaseError);
            expect(String(caught)).toContain('is not the merged tree');
          },
        }),
        it({
          name: 'reports another refusal of the update with what GitHub said',
          fn: async () => {
            await using at = await repository(elsewhere);
            const caught = await thrownByMerge({
              at,
              github: {
                updates: [{
                  status: 1,
                  stdout: '',
                  stderr: 'gh: Resource not accessible by integration (HTTP 403)',
                }],
              },
            });
            expect(caught).toBeInstanceOf(CrateReleaseError);
            expect(String(caught)).toContain('HTTP 403');
          },
        }),
        it({
          name: 'says whether the branch moved is unknown when the PATCH answer is lost',
          fn: async () => {
            await using at = await repository(elsewhere);
            const caught = await thrownByMerge({
              at,
              github: {
                updates: [{
                  status: 1,
                  stdout: '',
                  stderr: 'Post "https://api.github.com/repos/o/r/git/refs/heads/main": dial tcp 140.82.121.4:443: i/o timeout',
                }],
              },
            });
            expect(caught).toBeInstanceOf(CrateReleaseError);
            expect(String(caught)).toContain('unknown');
            expect(String(caught)).not.toContain('did not move');
          },
        }),
      ],
    }),
  ],
});

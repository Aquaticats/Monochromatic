/**
 The two programs of the release workflows that only a runner starts, `bin/prepare-release.ts` and
 `bin/merge-release.ts`, started with the command their workflow step gives and the variables it passes, in a checkout
 whose `gh`, `git` and `curl` are stand-ins. No request leaves the machine.

 @module
 */

import { spawnSync } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { failureExitCode } from './constants.ts';
import captured from './fixture/gh-answers-about-release-branches.json' with { type: 'json' };
import {
  createStubFixture,
  type StubFixture,
} from './stub-tools-fixture.ts';
import {
  blockBelow,
  indentOf,
  jobBlocks,
  runScripts,
  stepBlocks,
} from './workflow-text.ts';

/**
 This checkout's root, whose workflows name the commands.
 */
const repositoryRoot = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 What a workflow step starts, and the names of the variables it passes.
 */
type Step = {
  readonly command: string;
  readonly variables: readonly string[];
};

/**
 Read the step of a job that runs a program.

 @param workflow - workflow file name

 @param job - job id

 @param program - file name of the program the step runs

 @returns the command with the program's path made absolute, and the step's variable names
 */
async function stepRunning({
  workflow,
  job,
  program,
}: {
  readonly workflow: string;
  readonly job: string;
  readonly program: string;
}): Promise<Step> {
  const lines = (await readFile(
    resolve(
      repositoryRoot,
      '.github/workflows',
      workflow,
    ),
    'utf8',
  )).split('\n');
  const found = jobBlocks(lines)
    .find(function isJob({ id }) {
      return id === job;
    });
  const step = stepBlocks(found?.lines ?? [])
    .find(function runsProgram(block) {
      return block.some(function names(line) {
        return line.includes(program);
      });
    });
  if (step === undefined)
    throw new Error(`${workflow} has no step of ${job} that runs ${program}.`);
  const command = runScripts(step)
    .flat()
    .join('\n');
  const at = step.findIndex(function opensVariables(line) {
    return line.trim() === 'env:';
  });
  const variables = at === (-1)
    ? []
    : blockBelow({
      lines: step,
      at,
      stopsAt: indentOf(step[at] ?? '') + 1,
    })
      .map(function nameOfVariable(line) {
        return line.trim()
          .split(':')[0] ?? '';
      })
      .filter(function isName(name) {
        return (name !== '') && (!name.startsWith('#'));
      });
  return {
    command: command.replace(
      'node package/',
      `node ${repositoryRoot}/package/`,
    ),
    variables,
  };
}

/**
 Run a step's command in a fixture checkout.

 @param fixture - the checkout with its stand-ins

 @param command - the step's command

 @param variables - what the runner and the step set

 @returns how it ended
 */
function runStep({
  fixture,
  command,
  variables,
}: {
  readonly fixture: StubFixture;
  readonly command: string;
  readonly variables: Readonly<Record<string, string>>;
}): {
  readonly status: number;
  readonly output: string;
} {
  const child = spawnSync(
    'bash',
    [
      '-c',
      command,
    ],
    {
      cwd: fixture.directory,
      env: {
        ...fixture.environment(),
        ...variables,
      },
      encoding: 'utf8',
    },
  );
  return {
    // A program a signal ended has no status, which counts as a failure.
    status: child.status ?? failureExitCode,
    output: `${child.stdout}${child.stderr}`,
  };
}

/**
 Made-up object names.
 */
const named = 'a'.repeat(40);
const bump = 'b'.repeat(40);
const mainHead = 'c'.repeat(40);
const mergedTree = 'e'.repeat(40);

/**
 What the stub of a lookup that finds nothing leaves.

 @param fixture - the checkout

 @param key - stub key
 */
async function scriptAbsent({
  fixture,
  key,
}: {
  readonly fixture: StubFixture;
  readonly key: string;
}): Promise<void> {
  await fixture.script({
    key,
    stdout: JSON.stringify(captured.refNotFound),
    stderr: captured.refNotFoundErrorText,
    status: 1,
  });
}

/**
 The calls of `gh` that make, move or delete something.

 @param fixture - the checkout

 @returns each as its arguments joined by spaces
 */
async function writesOf(fixture: StubFixture): Promise<readonly string[]> {
  return (await fixture.calls())
    .filter(function ofGh(call) {
      return call.program === 'gh';
    })
    .map(function joined(call) {
      return call.args
        .join(' ');
    })
    .filter(function changes(line) {
      return line.includes('--method=') || line.includes('--input=');
    });
}

await describe({
  name: '',
  children: [
    describe({
      name: 'prepare-release.ts as crate-release.yml starts it',
      children: [
        it({
          name: 'checks the commit, tries the tag, makes the release branch at the commit and tells the next step its name',
          fn: async () => {
            const step = await stepRunning({
              workflow: 'crate-release.yml',
              job: 'release',
              program: 'prepare-release.ts',
            });
            expect(step.variables.toSorted()).toEqual([
              'CRATE',
              'DRY_RUN',
              'GH_TOKEN',
              'TO',
            ]);
            await using fixture = await createStubFixture();
            await fixture.write({
              path: 'package/crate-release/cli/release-machinery-generation.json',
              text: await readFile(
                resolve(
                  import.meta.dirname,
                  '..',
                  'release-machinery-generation.json',
                ),
                'utf8',
              ),
            });
            await fixture.script({
              key: `gh.api-repos_o_r_compare_${named}...${mainHead}`,
              stdout: JSON.stringify({ status: 'ahead' }),
            });
            await fixture.script({
              key: `gh.api-repos_o_r_contents_package_crate-release_cli_release-machinery-generation.json?ref=${named}`,
              stdout: await fixture.read('package/crate-release/cli/release-machinery-generation.json'),
            });
            await fixture.script({
              key: 'curl',
              stdout: JSON.stringify({ errors: [{ detail: 'no such version' }] }),
            });
            await scriptAbsent({
              fixture,
              key: 'gh.api-repos_o_r_git_ref_tags_forbidden-strings-v0.6.1',
            });
            await scriptAbsent({
              fixture,
              key: 'gh.api-repos_o_r_git_ref_heads_release_forbidden-strings-0.6.1',
            });
            await fixture.script({
              key: 'gh.api-repos_o_r_git_refs_heads_release_tag-check-forbidden-strings-0.6.1',
              stdout: JSON.stringify(captured.deleteOfMissingRef),
              stderr: captured.deleteOfMissingRefErrorText,
              status: 1,
            });
            await fixture.script({
              key: 'gh.api-repos_o_r_git_matching-refs_heads_release_forbidden-strings-',
              stdout: '[]',
            });
            const outputs = resolve(
              fixture.directory,
              'github-output',
            );
            const run = runStep({
              fixture,
              command: `${step.command} --root '${fixture.directory}'`,
              variables: {
                CRATE: 'forbidden-strings',
                TO: '0.6.1',
                DRY_RUN: 'false',
                GH_TOKEN: 'token',
                RELEASE_SOURCE: named,
                GITHUB_REF_NAME: 'main',
                GITHUB_SHA: mainHead,
                GITHUB_REPOSITORY: 'o/r',
                GITHUB_OUTPUT: outputs,
              },
            });
            expect(run.output).not.toContain('::error::');
            expect(run.status).toBe(0);
            expect(await readFile(outputs, 'utf8')).toBe('release_branch=release/forbidden-strings-0.6.1\n');
            expect(await writesOf(fixture)).toEqual([
              'api repos/o/r/git/refs/heads/release/tag-check-forbidden-strings-0.6.1 --method=DELETE',
              `api repos/o/r/git/refs --method=POST --raw-field=ref=refs/heads/release/tag-check-forbidden-strings-0.6.1 --raw-field=sha=${named}`,
              'api repos/o/r/git/refs/heads/release/tag-check-forbidden-strings-0.6.1 --method=DELETE',
              `api repos/o/r/git/refs --method=POST --raw-field=ref=refs/heads/release/forbidden-strings-0.6.1 --raw-field=sha=${named}`,
            ]);
          },
        }),
      ],
    }),
    describe({
      name: 'merge-release.ts as cargo-publish.yml starts it',
      children: [
        it({
          name: 'merges the bump of an alpha of a library, for which the run has no publish job, and deletes its branch',
          fn: async () => {
            const step = await stepRunning({
              workflow: 'cargo-publish.yml',
              job: 'merge-release',
              program: 'merge-release.ts',
            });
            expect(step.variables.toSorted()).toEqual([
              'DEFAULT_BRANCH',
              'DRY_RUN',
              'GH_TOKEN',
              'INPUT_CRATE',
              'NEEDS',
              'RELEASE_COMMIT',
            ]);
            await using fixture = await createStubFixture();
            await fixture.write({
              path: 'package/file-enforcer/core-rust/Cargo.toml',
              text: '[package]\nname = "monochromatic-file-enforcer"\nversion = "0.1.3-alpha.14"\n',
            });
            const branch = 'release_monochromatic-file-enforcer-0.1.3-alpha.14';
            const answers: Readonly<Record<string, string>> = {
              'gh.api-repos_o_r_git_ref_heads_main': JSON.stringify({
                object: {
                  type: 'commit',
                  sha: mainHead,
                },
              }),
              [`gh.api-repos_o_r_compare_${bump}...${mainHead}`]: JSON.stringify({ status: 'diverged' }),
              'git.fetch': '',
              'git.merge-tree': `${mergedTree}\n`,
              'git.rev-parse': `${'f'.repeat(40)}\n`,
              'git.diff-tree': '',
              'gh.api-repos_o_r_git_trees': JSON.stringify({ sha: mergedTree }),
              'gh.api-repos_o_r_git_commits': JSON.stringify(captured.commitByJobToken),
              'gh.api-repos_o_r_git_refs_heads_main': JSON.stringify(captured.refUpdated),
              [`gh.api-repos_o_r_git_ref_heads_${branch}`]: JSON.stringify({
                object: {
                  type: 'commit',
                  sha: bump,
                },
              }),
              [`gh.api-repos_o_r_git_refs_heads_${branch}`]: '',
            };
            await Promise.all(Object.keys(answers)
              .map(async function script(key) {
                await fixture.script({
                  key,
                  stdout: answers[key] ?? '',
                });
              }));
            // git grep finds no manifest that names the crate.
            await fixture.script({
              key: 'git.grep',
              status: 1,
            });
            const run = runStep({
              fixture,
              command: step.command,
              variables: {
                NEEDS: JSON.stringify({
                  detect: { result: 'success' },
                  'publish-crate': { result: 'skipped' },
                  'publish-crate-alpha': { result: 'skipped' },
                  'create-release-alpha': { result: 'skipped' },
                  'create-release-alpha-tested': { result: 'skipped' },
                }),
                INPUT_CRATE: 'monochromatic-file-enforcer',
                RELEASE_COMMIT: bump,
                DRY_RUN: 'false',
                DEFAULT_BRANCH: 'main',
                GH_TOKEN: 'token',
                GITHUB_REF: 'refs/heads/release/monochromatic-file-enforcer-0.1.3-alpha.14',
                GITHUB_REPOSITORY: 'o/r',
                RUNNER_TEMP: fixture.directory,
              },
            });
            expect(run.output).not.toContain('::error::');
            expect(run.status).toBe(0);
            expect(run.output).toContain('signed by GitHub: true');
            expect(await writesOf(fixture)).toEqual([
              `api repos/o/r/git/trees --input=${fixture.directory}/crate-release-merge-tree.json`,
              `api repos/o/r/git/commits --input=${fixture.directory}/crate-release-merge-commit.json`,
              `api repos/o/r/git/refs/heads/main --method=PATCH --raw-field=sha=${captured.commitByJobToken.sha} --field=force=false`,
              'api repos/o/r/git/refs/heads/release/monochromatic-file-enforcer-0.1.3-alpha.14 --method=DELETE',
            ]);
          },
        }),
        it({
          name: 'fails with the name of the variable when the step passes none',
          fn: async () => {
            const step = await stepRunning({
              workflow: 'cargo-publish.yml',
              job: 'merge-release',
              program: 'merge-release.ts',
            });
            await using fixture = await createStubFixture();
            const run = runStep({
              fixture,
              command: step.command,
              variables: {
                INPUT_CRATE: '',
              },
            });
            expect(run.status).not.toBe(0);
            expect(run.output).toContain('INPUT_CRATE');
          },
        }),
      ],
    }),
  ],
});

import { existsSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { defaultWorkflow, } from './constants.ts';
import { loadCrateRegistry, type RegistryEntry, } from './crate-registry.ts';
import { findRepositoryRoot, } from './repository-root.ts';
import {
  blockBelow,
  indentOf,
  type JobBlock,
  jobBlocks,
} from './workflow-text.ts';

/**
 Repository root, found from this package like the executables do.
 */
const root = findRepositoryRoot({
  startDirectory: import.meta.dirname,
  exists: existsSync,
});

/**
 The registry this package ships.
 */
const registry = await loadCrateRegistry({
  packageDirectory: join(
    root,
    'package',
    'crate-release',
    'cli',
  ),
  readText: async function readText(path) {
    return await readFile(
      path,
      'utf8',
    );
  },
});

/**
 Lines of the publish workflow.
 */
const publishLines = (await readFile(
  join(
    root,
    '.github/workflows',
    defaultWorkflow,
  ),
  'utf8',
)).split('\n');

/**
 Prefix of every Namespace machine's GitHub runner label.
 */
const namespaceRunnerPrefix = 'nscloud-';

/**
 Every job of the publish workflow.
 */
const publishJobs = jobBlocks(publishLines);

/**
 Whether a line carries workflow code rather than a comment.

 @param line - one line of a workflow file

 @returns true when the trimmed line starts no comment
 */
function isCodeLine(line: string): boolean {
  return !line.trim()
    .startsWith('#');
}

/**
 The `permissions` a workflow or job block declares.
 */
type DeclaredPermissions = {
  readonly declared: boolean;
  readonly entries: ReadonlyMap<string, string>;
};

/**
 The `permissions` entries a workflow or job block declares.

 @param lines - lines of the workflow or one job

 @returns whether the block declares `permissions` and its scope and access entries
 */
function permissionsOf(lines: readonly string[]): DeclaredPermissions {
  /**
   Line of the `permissions` key.
   */
  const at = lines.findIndex(function isPermissions(line) {
    return line.trim()
      .startsWith('permissions:');
  });
  if (at === (-1))
    return {
      declared: false,
      entries: new Map(),
    };
  /**
   Text after the key on the same line.
   */
  const inline = lines[at]?.trim()
    .slice('permissions:'.length)
    .trim() ?? '';
  if (inline === '{}')
    return {
      declared: true,
      entries: new Map(),
    };
  const block = blockBelow({
    lines,
    at,
    stopsAt: indentOf(lines[at] ?? '') + 1,
  });
  return {
    declared: true,
    entries: new Map(block
      .filter(function isEntry(line) {
        return (line.trim() !== '') && isCodeLine(line);
      })
      .map(function entryOf(line) {
        /**
         Position of the colon after the scope.
         */
        const colon = line.indexOf(':');
        return [
          line.slice(
            0,
            colon,
          ).trim(),
          line.slice(colon + 1)
            .trim(),
        ] as const;
      })),
  };
}

/**
 The job ids a job declares in its `needs` list.

 @param job - one job of a workflow

 @returns the job ids, in the order written
 */
function needsOf(job: JobBlock): readonly string[] {
  /**
   The `needs` line, or empty when the job has none.
   */
  const line = job.lines.find(function isNeeds(entry) {
    return entry.trim()
      .startsWith('needs:');
  });
  if (line === undefined)
    return [];
  return line.trim()
    .slice('needs:'.length)
    .replaceAll(
    '[',
    ''
    )
    .replaceAll(
    ']',
    ''
    )
    .split(',')
    .map(function trimmed(entry) {
      return entry.trim();
    })
    .filter(function named(entry) {
      return entry !== '';
    });
}

/**
 The condition line of a job.

 @param job - one job of a workflow

 @returns the text after `if:`, or empty when the job has no condition
 */
function conditionOf(job: JobBlock): string {
  /**
   The `if` line, or empty when the job has none.
   */
  const line = job.lines.find(function isIf(entry) {
    return entry.trim()
      .startsWith('if:');
  });
  return line === undefined ? '' : line.trim()
    .slice('if:'.length)
    .trim();
}

/**
 One job of the workflow by its identifier.

 @param id - job identifier

 @returns the job

 @throws Error when the workflow has no such job
 */
function jobOf(id: string): JobBlock {
  /**
   The job found by identifier.
   */
  const job = publishJobs.find(function isJob(candidate) {
    return candidate.id === id;
  });
  if (job === undefined)
    throw new Error(`The publish workflow holds no job named ${id}.`);
  return job;
}

/**
 Every Namespace runner label the registry names for a release archive.

 @param entries - the registry entries to read

 @returns the labels that start with the Namespace prefix
 */
function namespaceRunnerLabelsOf(entries: Iterable<RegistryEntry>): readonly string[] {
  /**
   The labels gathered so far.
   */
  const labels = new Set<string>();
  for (const entry of entries) {
    for (const build of entry.publishSettings.githubRelease?.builds ?? []) {
      if (build.runner.startsWith(namespaceRunnerPrefix))
        labels.add(build.runner);
    }
  }
  return [...labels];
}

/**
 Whether a job runs on a Namespace machine.

 The publish workflow's build job takes its runner from the `build_binaries` matrix, whose entries come from
 `releasable-crates.json`, so the registry's runner labels decide that job too.

 @param options - the job and the Namespace runner labels the registry names

 @returns true when the job names or can take a Namespace runner label
 */
function jobRunsOnNamespace({
  job,
  namespaceLabels,
}: {
  readonly job: JobBlock;
  readonly namespaceLabels: readonly string[];
}): boolean {
  /**
   The job's `runs-on` text, joined so an expression can be read.
   */
  const runnerText = job.lines
    .filter(function isRunsOn(line) {
      return line.trim()
        .startsWith('runs-on:');
    })
    .join(' ');
  if (runnerText.includes(namespaceRunnerPrefix)
    || namespaceLabels.some(function appears(label) {
      return runnerText.includes(label);
    }))
    return true;
  /**
   Whether the job's legs come from the registry's build list.
   */
  const takesRegistryBuilds = job.lines.some(function isBuildMatrix(line) {
    return line.includes('fromJSON(needs.detect.outputs.build_binaries)');
  });
  return takesRegistryBuilds && (namespaceLabels.length > 0);
}

/**
 The job that attests the archives of the run.

 @returns the job that runs the attestation action

 @throws Error when no job attests the archives
 */
function signingJobOf(): JobBlock {
  /**
   The job that runs the attestation action.
   */
  const job = publishJobs.find(function attests(candidate) {
    return candidate.lines.some(function usesAttest(line) {
      return isCodeLine(line) && line.includes('actions/attest-build-provenance@');
    });
  });
  if (job === undefined)
    throw new Error('The publish workflow holds no job that attests the archives.');
  return job;
}

/**
 The job ids that create a release, which have to wait for the signing.
 */
const releaseJobIds: readonly string[] = [
  'create-release',
  'create-release-alpha',
  'create-release-alpha-tested',
];

await describe({
  name: 'the publish workflow on Namespace machines',
  children: [
    it({
      name: 'gives every job that runs on a Namespace machine contents: read alone and names no secret',
      fn: async () => {
        /**
         The Namespace runner labels the registry names.
         */
        const namespaceLabels = namespaceRunnerLabelsOf(registry.values());
        // The control: the registry still names a Namespace machine, so the check below has a job to inspect.
        expect(namespaceLabels.length).toBeGreaterThan(0);
        /**
         The workflow's top-level permissions, which jobs without their own inherit.
         */
        const topLevel = permissionsOf(publishLines).entries;
        /**
         The jobs that run on a Namespace machine.
         */
        const namespaceJobs = publishJobs.filter(function isNamespace(job) {
          return jobRunsOnNamespace({
            job,
            namespaceLabels,
          });
        });
        expect(namespaceJobs.map(function idOf(job) {
          return job.id;
        })).toContain('build-binary');
        /**
         Every permission or secret the Namespace jobs break.
         */
        const offenders = namespaceJobs.flatMap(function offencesOf(job) {
          /**
           The job's effective permissions.
           */
          const declaredPermissions = permissionsOf(job.lines);
          const permissions = declaredPermissions.declared ? declaredPermissions.entries : topLevel;
          /**
           Whether the job holds contents: read and nothing else.
           */
          const holdsOnlyContentsRead = (permissions.size === 1) && (permissions.get('contents') === 'read');
          /**
           The job's lines that name a secret.
           */
          const secretLines = job.lines
            .filter(isCodeLine)
            .filter(function namesSecret(line) {
              return line.includes('secrets.');
            })
            .map(function trimmed(line) {
              return line.trim();
            });
          /**
           The job's offences.
           */
          const offences: string[] = [];
          if (!holdsOnlyContentsRead) {
            /**
             The permissions as text, for the failure line.
             */
            const written = [...permissions.entries()]
              .map(function pair([scope, access]) {
                return `${scope}: ${access}`;
              })
              .join(', ');
            offences.push(`${job.id} holds ${written === '' ? 'no permissions' : written}`);
          }
          for (const line of secretLines)
            offences.push(`${job.id} names a secret: ${line}`);
          return offences;
        });
        expect(offenders).toEqual([]);
      },
    }),
    it({
      name: 'takes the test-crate runner from the plan\'s matrix and prepares a Namespace machine only for a leg that asks for one',
      fn: async () => {
        const testJob = jobOf('test-crate');
        expect(testJob.lines.join('\n')).toContain(`runs-on: \${{ matrix.runner }}`);
        const prepare = testJob.lines.join('\n');
        expect(prepare).toContain('- name: Prepare a Namespace machine and the caches it keeps');
        expect(prepare).toContain(`if: \${{ matrix.namespaceMachine }}`);
        expect(prepare).toContain('uses: ./.github/actions/namespace-machine-setup');
      },
    }),
    it({
      name: 'gives every crate with a speed task its own speed job on the test runner, prepared with its needs and without the stored copy',
      fn: async () => {
        const speedJob = jobOf('speed-crate');
        const text = speedJob.lines.join('\n');
        expect(text).toContain(`if: \${{ needs.detect.outputs.crate_speed_tests != '[]' }}`);
        expect(text).toContain(`include: \${{ fromJSON(needs.detect.outputs.crate_speed_tests) }}`);
        expect(text).toContain(`runs-on: \${{ matrix.runner }}`);
        expect(text).toContain(`if: \${{ matrix.namespaceMachine }}`);
        expect(text).toContain('uses: ./.github/actions/namespace-machine-setup');
        expect(text).toContain('crate-publish-speed-step.ts');
        expect(text).not.toContain('actions/cache/restore@');
      },
    }),
    it({
      name: 'builds every Mac archive on the Namespace Mac without a cache label and without namespace-machine-setup',
      fn: async () => {
        /**
         The build entries of the Mac target in the registry.
         */
        const macBuilds = [...registry.values()].flatMap(function macBuildsOf(entry) {
          return (entry.publishSettings.githubRelease?.builds ?? [])
            .filter(function isMac(build) {
              return build.target === 'aarch64-apple-darwin';
            });
        });
        expect(macBuilds.length).toBeGreaterThan(0);
        expect(macBuilds.filter(function anotherRunner(build) {
          return build.runner !== 'nscloud-macos-sequoia-arm64-6x14';
        })).toEqual([]);
        expect(namespaceRunnerLabelsOf(registry.values()).filter(function cached(label) {
          return label.includes('with-cache');
        })).toEqual([]);
        /**
         The build job's text.
         */
        const buildJob = jobOf('build-binary');
        expect(buildJob.lines.join('\n')).not.toContain('namespace-machine-setup');
      },
    }),
  ],
});

await describe({
  name: 'the publish workflow signing',
  children: [
    it({
      name: 'signs every archive in one job on GitHub and stays out of a dry run',
      fn: async () => {
        /**
         The job that attests the archives.
         */
        const signingJob = signingJobOf();
        expect(signingJob.id).toBe('attest-binary');
        /**
         The signing job's text without comments.
         */
        const text = signingJob.lines
          .filter(isCodeLine)
          .join('\n');
        expect(text).toContain('runs-on: ubuntu-latest');
        expect(text).toContain('pattern: archive.*');
        expect(text).toContain(`subject-path: \${{ runner.temp }}/archives/*`);
        expect(conditionOf(signingJob)).toContain('!inputs.dry-run');
      },
    }),
    it({
      name: 'signs the archives that were built when the build of another crate failed',
      fn: async () => {
        /**
         When the archives are signed.
         */
        const condition = conditionOf(signingJobOf());
        expect(condition).toContain("needs.build-binary.result == 'success'");
        expect(condition).toContain("needs.build-binary.result == 'failure'");
      },
    }),
    it({
      name: 'lets the merge job run after a failed signing, so that it says why nothing is merged',
      fn: async () => {
        /**
         The job that merges the version bump.
         */
        const mergeJob = jobOf('merge-release');
        /**
         The job that attests the archives.
         */
        const signingJob = signingJobOf();
        expect(needsOf(mergeJob)).toContain(signingJob.id);
        expect(conditionOf(mergeJob)
          .includes(`needs.${signingJob.id}.result`)).toBe(false);
      },
    }),
    it({
      name: 'makes every release job wait for the signing in a real release with archives',
      fn: async () => {
        /**
         The job that attests the archives.
         */
        const signingJob = signingJobOf();
        for (const id of releaseJobIds) {
          /**
           The release job.
           */
          const job = jobOf(id);
          expect(needsOf(job)).toContain(signingJob.id);
          /**
           The job's condition.
           */
          const condition = conditionOf(job);
          expect(condition).toContain(`needs.${signingJob.id}.result == 'success'`);
          expect(condition).toContain('inputs.dry-run');
          expect(condition).toContain("needs.detect.outputs.build_binaries == '[]'");
        }
      },
    }),
  ],
});

await describe({
  name: 'the Git wrapper checks beside a release',
  children: [
    it({
      name: 'calls both workflows from jobs that need detect, check the release commit, and run for the wrapper alone unless a dry run asks for them',
      fn: async () => {
        /**
         The two called workflows and the input that starts them in a dry run.
         */
        const checks = [
          {
            id: 'git-wrapper-release-check',
            workflow: './.github/workflows/git-wrapper-release-check.yml',
          },
          {
            id: 'git-wrapper-zfs-worktree-tests',
            workflow: './.github/workflows/git-wrapper-zfs-worktree-tests.yml',
          },
        ];
        expect(publishLines).toContain('      run-git-wrapper-release-checks:');
        expect(publishLines).toContain('      build-and-test-only:');
        for (const check of checks) {
          /**
           The job that calls one check.
           */
          const job = jobOf(check.id);
          expect(needsOf(job)).toContain('detect');
          /**
           Its lines as text.
           */
          const text = job.lines.join('\n');
          expect(text).toContain(`uses: ${check.workflow}`);
          expect(text).toContain(`commit: \${{ github.sha }}`);
          /**
           Its condition.
           */
          const condition = conditionOf(job);
          expect(condition).toContain('needs.detect.outputs.build_binaries');
          expect(condition).toContain('"crate":"monochromatic-git-policy-cli"');
          expect(condition).toContain('inputs.dry-run');
          expect(condition).toContain('inputs.run-git-wrapper-release-checks');
          expect(condition).toContain('!inputs.build-and-test-only');
          expect(condition).toContain('(!inputs.dry-run || (inputs.run-git-wrapper-release-checks && !inputs.build-and-test-only))');
          /**
           Its permissions: the ZFS suite also rents machines at Google with a job note, so it carries `id-token: write`.
           */
          const declared = permissionsOf(job.lines);
          expect(declared.declared).toBe(true);
          expect([...declared.entries]).toEqual(check.id === 'git-wrapper-zfs-worktree-tests'
            ? [['contents', 'read'], ['id-token', 'write']]
            : [['contents', 'read']]);
          if (check.id === 'git-wrapper-zfs-worktree-tests') {
            expect(text).toContain('rental: on-demand');
            expect(text).toContain(`GOOGLE_PROJECT: \${{ secrets.GOOGLE_PROJECT }}`);
            expect(text).toContain(`GOOGLE_SIGN_IN_PROVIDER: \${{ secrets.GOOGLE_SIGN_IN_PROVIDER }}`);
            expect(text).toContain(`GOOGLE_SIGN_IN_ACCOUNT: \${{ secrets.GOOGLE_SIGN_IN_ACCOUNT }}`);
          }
        }
      },
    }),
    it({
      name: 'lets no job wait for either check, so a release goes out while they run and when they are red',
      fn: async () => {
        /**
         The two check job ids, which every job must ignore.
         */
        const checks = ['git-wrapper-release-check', 'git-wrapper-zfs-worktree-tests'];
        const ids = publishJobs.map(function idOf(job) {
          return job.id;
        });
        for (const check of checks)
          expect(ids).toContain(check);
        /**
         Jobs that wait for either check.
         */
        const waiting = publishJobs.filter(function waitsForCheck(job) {
          return needsOf(job).some(function isCheck(id) {
            return checks.includes(id);
          });
        });
        expect(waiting.map(function idOf(job) {
          return job.id;
        })).toEqual([]);
        for (const id of [
          'publish-crate',
          'publish-crate-stage-2',
          'publish-crate-stage-3',
          'publish-crate-alpha',
          'create-release',
          'create-release-alpha',
          'create-release-alpha-tested',
          'merge-release',
        ]) {
          /**
           One release or publish job.
           */
          const job = jobOf(id);
          for (const check of checks) {
            expect(needsOf(job)).not.toContain(check);
            expect(conditionOf(job)).not.toContain(`needs.${check}`);
          }
        }
      },
    }),
    it({
      name: 'uploads nothing to crates.io before every archive of the run is built, because an upload cannot be taken back',
      fn: async () => {
        for (const id of [
          'publish-crate',
          'publish-crate-stage-2',
          'publish-crate-stage-3',
        ]) {
          /**
           One job that uploads.
           */
          const job = jobOf(id);
          expect(needsOf(job)).toContain('build-binary');
          expect(conditionOf(job)).toContain(
            "(needs.build-binary.result == 'success' || needs.build-binary.result == 'skipped')",
          );
        }
      },
    }),
  ],
});

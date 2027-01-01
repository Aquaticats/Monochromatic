import { existsSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  defaultWorkflow,
  detectProgramPath,
  detectionOutputFields,
} from './constants.ts';
import { emptyPlanOutputs, } from './detect-publish-outputs.ts';
import { findRepositoryRoot } from './repository-root.ts';
import {
  type JobBlock,
  jobBlocks,
  runScripts,
  stepBlocks,
} from './workflow-text.ts';

/**
 Repository root, found from this package like the executables do.
 */
const root = findRepositoryRoot({
  startDirectory: import.meta.dirname,
  exists: existsSync,
});

/**
 Read a repository file as lines.

 @param path - repository-relative path
 @returns the file's lines
 */
async function readRepositoryLines(path: string): Promise<readonly string[]> {
  return (await readFile(
    join(
      root,
      path
    ),
    'utf8'
  )).split('\n');
}

/**
 Lines of the publish workflow.
 */
const publishLines = await readRepositoryLines(`.github/workflows/${defaultWorkflow}`);

/**
 Lines of the composite action every publish job runs.
 */
const publishActionLines = await readRepositoryLines('.github/actions/cargo-publish-crate/action.yml');

/**
 Lines of the composite action every release job runs.
 */
const releaseActionLines = await readRepositoryLines('.github/actions/cargo-github-release-crate/action.yml');

/**
 The line by which a job runs that action.
 */
const releaseActionUse = './.github/actions/cargo-github-release-crate';

/**
 Every job of the publish workflow.
 */
const jobs = jobBlocks(publishLines);

/**
 The names of the detect job's outputs, as the program writes them.
 */
const programOutputs = emptyPlanOutputs({ errors: [] })
  .map(function nameOf([name]) {
    return name;
  });

//region Reading the workflow

/**
 Text of a step without its comment lines.

 @param step - lines of the step

 @returns the step as text, so a word in a comment does not count
 */
function stepText(step: readonly string[]): string {
  return step.filter(function isCode(line) {
    return !line.trim()
      .startsWith('#');
  })
    .join('\n');
}

/**
 The value of a `key: value` line of a step, or an empty text when there is none.

 @param step - lines of the step

 @param key - key without its colon

 @returns the value after the key
 */
function stepValue({
  step,
  key,
}: {
  readonly step: readonly string[];
  readonly key: string;
}): string {
  const line = step.map(function withoutDash(entry) {
    const trimmed = entry.trim();
    return trimmed.startsWith('- ') ? trimmed.slice('- '.length) : trimmed;
  })
    .find(function hasKey(candidate) {
      return candidate.startsWith(`${key}:`);
    });
  return line === undefined ? '' : line.slice(key.length + 1)
    .trim();
}

/**
 The `needs` entries a job declares on one line.

 @param job - one job

 @returns the job ids, in the order written
 */
function needsOf(job: JobBlock): readonly string[] {
  const written = (job.lines.find(function isNeeds(line) {
    return line.startsWith('    needs:');
  }) ?? '').slice('    needs:'.length)
    .trim();
  return written
    .replace(
    '[',
    ''
    )
    .replace(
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
 Every `needs.detect.outputs.<name>` the workflow names outside its comments.

 @returns the output names
 */
function detectOutputReferences(): readonly string[] {
  const marker = 'needs.detect.outputs.';
  return publishLines.filter(function isCode(line) {
    return !line.trim()
      .startsWith('#');
  })
    .flatMap(function references(line) {
      return line.split(marker)
        .slice(1)
        .map(function nameAtStart(rest) {
          const end = rest.split('')
            .findIndex(function endsName(character) {
              return !('abcdefghijklmnopqrstuvwxyz0123456789_-'.includes(character));
            });
          return end === (-1) ? rest : rest.slice(
            0,
            end
          );
        });
    });
}

/**
 Every job a job waits for, directly or through another one.

 @param job - one job

 @returns the job ids, each once
 */
function everyNeedOf(job: JobBlock): readonly string[] {
  /**
   The jobs found so far.
   */
  const found = new Set<string>();
  /**
   The jobs still to be followed.
   */
  const open = [...needsOf(job)];
  for (let id = open.pop(); id !== undefined; id = open.pop()) {
    if (found.has(id))
      continue;
    found.add(id);
    /**
     The job of that id.
     */
    const needed = jobs.find(function hasId(candidate) {
      return candidate.id === id;
    });
    if (needed !== undefined)
      open.push(...needsOf(needed));
  }
  return [...found];
}

//endregion Reading the workflow

/**
 The jobs that publish or release a crate.
 */
const publishingJobs = jobs.filter(function publishes(job) {
  const text = stepText(job.lines);
  return text.includes('./.github/actions/cargo-publish-crate') || text.includes(releaseActionUse);
});

/**
 The jobs of alphas, which wait for no test job.
 */
const alphaJobIds: readonly string[] = [
  'publish-crate-alpha',
  'create-release-alpha',
];

/**
 The one `detect` job.
 */
const detectJob = jobs.find(function isTheDetect(job) {
  return job.id === 'detect';
});

/**
 Words that mark a step of the publish action as one that touches crates.io.
 */
const cratesIOMarkers: readonly string[] = [
  'crates-io-auth',
  'crate-publish-step.ts wait-for-dependencies',
  'crate-publish-step.ts package',
  'crate-publish-step.ts publish',
  'attest-build-provenance',
];

await describe({
  name: 'the publish workflow decides every job in one detect job',
  children: [
    //region One detect job for the whole registry

    describe({
      name: 'one detect job',
      children: [
        it({
          name: 'has exactly one detect job, and no job per crate',
          fn: async () => {
            expect(jobs.map(function idOf(job) {
              return job.id;
            })).toEqual([
              'detect',
              'detection-result',
              'test-crate',
              'speed-crate',
              'publish-crate',
              'publish-crate-stage-2',
              'publish-crate-stage-3',
              'publish-crate-alpha',
              'build-binary',
              'attest-binary',
              'async-prompt-speed',
              'git-wrapper-release-check',
              'git-wrapper-zfs-worktree-tests',
              'create-release',
              'create-release-alpha',
              'create-release-alpha-tested',
              'merge-release',
            ]);
          },
        }),
        it({
          name: 'runs the repository\'s own tested program, not a script of the workflow',
          fn: async () => {
            const scripts = runScripts(detectJob?.lines ?? []).map(function joined(lines) {
              return lines.join('\n');
            });
            expect(scripts).toContain(`node ${detectProgramPath}`);
            const program = join(
              root,
              detectProgramPath,
            );
            expect(existsSync(program)).toBe(true);
          },
        }),
        it({
          name: 'installs the pinned Node before the program runs, because a TypeScript program needs a Node that strips types',
          fn: async () => {
            const steps = stepBlocks(detectJob?.lines ?? []);
            const runsAt = steps.findIndex(function isDetectStep(step) {
              return stepValue({
                step,
                key: 'id'
              }) === 'detect';
            });
            const setsUpAt = steps.findIndex(function isSetup(step) {
              return stepText(step)
                .includes('./.github/actions/pants-setup');
            });
            expect(runsAt).toBeGreaterThan(-1);
            expect(setsUpAt).toBeGreaterThan(-1);
            expect(setsUpAt).toBeLessThan(runsAt);
          },
        }),
        it({
          name: 'declares exactly the outputs the program writes',
          fn: async () => {
            const lines = detectJob?.lines ?? [];
            const outputsAt = lines.indexOf('    outputs:');
            const declared = lines.slice(
              outputsAt + 1,
              lines.indexOf(
                '    steps:',
                outputsAt
              )
            )
              .map(function named(line) {
                return line.trim()
                  .split(':')[0] ?? '';
              });
            expect(declared).toEqual(programOutputs);
          },
        }),
        it({
          name: 'declares every output name the workflow reads, so a name that the job does not declare cannot read as an empty text',
          fn: async () => {
            const read = detectOutputReferences();
            expect(read.length).toBeGreaterThan(programOutputs.length);
            expect(read.filter(function undeclared(name) {
              return !programOutputs.includes(name);
            })).toEqual([]);
          },
        }),
        it({
          name: 'fails the run for a crate whose detection failed, in a job of its own, so no other crate\'s work is skipped',
          fn: async () => {
            const reporting = jobs.filter(function isReporter(job) {
              return job.lines.join('\n')
                .includes(`needs.detect.outputs.${detectionOutputFields.errors}`);
            });
            expect(reporting.map(function idOf(job) {
              return job.id;
            })).toEqual(['detection-result']);
            expect(runScripts(reporting[0]?.lines ?? []).flat()).toContain('exit 1');
            // The merge waits for it, so a run whose detection failed merges nothing; no publishing job waits for it.
            expect(jobs.filter(function waitsForIt(job) {
              return needsOf(job).includes('detection-result');
            }).map(function idOf(job) {
              return job.id;
            })).toEqual(['merge-release']);
          },
        }),
      ],
    }),

    //endregion One detect job for the whole registry

    //region The test gate

    describe({
      name: 'the test gate',
      children: [
        it({
          name: 'keeps every job that publishes or releases a version after its test jobs, also when one failed',
          fn: async () => {
            const waiting = publishingJobs.filter(function isForNoAlpha(job) {
              return !alphaJobIds.includes(job.id);
            });
            // The control: the three publish jobs, the release job and the tested alpha release job, beside the two
            // jobs of untested alphas.
            expect(waiting.length).toBe(5);
            expect(publishingJobs.length).toBe(waiting.length + alphaJobIds.length);
            for (const job of waiting) {
              expect(needsOf(job)).toContain('test-crate');
              // Without this a job that needs test-crate is skipped whole when one entry of its matrix failed.
              expect(job.lines.find(function isCondition(line) {
                return line.startsWith('    if:');
              })).toContain('!cancelled()');
              // None takes a leg the plan made for an untested alpha; the tested alpha release takes its own output.
              if (job.id === 'create-release-alpha-tested')
                expect(stepText(job.lines)).toContain('releases_alpha_tested');
              else
                expect(stepText(job.lines).includes('_alpha')).toBe(false);
            }
          },
        }),
        it({
          name: 'releases a tested alpha only after test-crate, in a job of its own that the other alpha jobs do not need',
          fn: async () => {
            const tested = jobs.find(function isTestedAlpha(job) {
              return job.id === 'create-release-alpha-tested';
            });
            expect(tested).toBeDefined();
            for (const id of ['create-release-alpha', 'publish-crate-alpha']) {
              const job = jobs.find(function isNamed(candidate) {
                return candidate.id === id;
              });
              expect(job).toBeDefined();
              expect(everyNeedOf(job as (typeof jobs)[number])).not.toContain('create-release-alpha-tested');
            }
            expect(needsOf(tested as (typeof jobs)[number])).toContain('test-crate');
          },
        }),
        it({
          name: 'publishes and releases an alpha through jobs that wait for no test job, fed by the alpha outputs alone',
          fn: async () => {
            const alphas = publishingJobs.filter(function isForAlphas(job) {
              return alphaJobIds.includes(job.id);
            });
            expect(alphas.map(function idOf(job) {
              return job.id;
            })).toEqual(alphaJobIds);
            for (const job of alphas) {
              // Also through another job: a release job that waited for one that waits for the tests would wait too.
              expect(everyNeedOf(job)).not.toContain('test-crate');
              expect(stepText(job.lines)).toContain('_alpha) }}');
              // An alpha goes to no crates.io, so no job of alphas may mint the token an upload needs.
              expect(stepText(job.lines).includes('id-token')).toBe(false);
            }
          },
        }),
        it({
          name: 'gives the test jobs no publishing credential, and ends none of them for another\'s failure',
          fn: async () => {
            const tests = stepText(jobs.find(function isTestJob(job) {
              return job.id === 'test-crate';
            })?.lines ?? []);
            expect(tests).toContain('fail-fast: false');
            expect(tests).toContain('    permissions:\n      contents: read\n    steps:');
            expect(tests.includes('id-token')).toBe(false);
            expect(tests.includes('crates-io-auth')).toBe(false);
          },
        }),
        it({
          name: 'refuses before any step of the publish action that attests or uploads, and nothing runs past the refusal',
          fn: async () => {
            const steps = stepBlocks(publishActionLines);
            const refusesAt = steps.findIndex(function isRefusal(step) {
              return stepText(step)
                .includes('crate-publish-step.ts require-tested');
            });
            expect(refusesAt).toBeGreaterThan(-1);
            const first = steps.findIndex(function touchesCratesIo(step) {
              return cratesIOMarkers.some(function appearsInStep(marker) {
                return stepText(step)
                  .includes(marker);
              });
            });
            expect(first).toBeGreaterThan(refusesAt);
            // A step of a composite action runs after a failed one only where its condition says so.
            for (const step of steps.slice(refusesAt)) {
              const condition = stepValue({
                step,
                key: 'if',
              });
              if (condition.includes('always()') || condition.includes('failure()'))
                expect(stepText(step)).toContain('crate-publish-step.ts report-cache');
              expect(stepValue({
                step,
                key: 'continue-on-error',
              })).toBe('');
            }
          },
        }),
        it({
          name: 'refuses in the release action before the step that creates the release, and both release jobs run it',
          fn: async () => {
            const steps = stepBlocks(releaseActionLines);
            const [refusesAt, createsAt] = ['refuse-unready', 'crate-github-release-step.ts create']
              .map(function positionOf(words) {
                return steps.findIndex(function holds(step) {
                  return stepText(step)
                    .includes(words);
                });
              });
            expect(refusesAt).toBeGreaterThan(-1);
            expect(createsAt).toBeGreaterThan(refusesAt ?? 0);
            for (const step of steps)
              expect(stepValue({
                step,
                key: 'if',
              }).includes('always()')).toBe(false);
            expect(jobs.filter(function runsTheAction(job) {
              return stepText(job.lines).includes(releaseActionUse);
            })
              .map(function idOf(job) {
                return job.id;
              })).toEqual([
                'create-release',
                'create-release-alpha',
                'create-release-alpha-tested',
              ]);
          },
        }),
      ],
    }),

    //endregion The test gate

    //region The crates.io label gate

    describe({
      name: 'the crates.io label gate',
      children: [
        it({
          name: 'gates every step of the publish action that touches crates.io on the version going there',
          fn: async () => {
            const touching = stepBlocks(publishActionLines).filter(function touchesCratesIo(step) {
              return cratesIOMarkers.some(function appearsInStep(marker) {
                return stepText(step)
                  .includes(marker);
              });
            });
            // The control: the markers find the wait, the package, the attestation, the sign-in and both uploads.
            expect(touching.length).toBe(cratesIOMarkers.length + 1);
            expect(touching.filter(function ungated(step) {
              return !stepValue({
                step,
                key: 'if'
              }).includes('fromJSON(inputs.leg).toCratesIo');
            })).toEqual([]);
          },
        }),
      ],
    }),

    //endregion The crates.io label gate
  ],
});

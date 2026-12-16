import { existsSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type CrateRegistry,
  loadCrateRegistry,
  registryCrateNames,
} from './crate-registry.ts';
import {
  alreadyOnCratesIoNotice,
  defaultWorkflow,
  detectProgramPath,
  detectionOutputFields,
  publishStateFields,
} from './constants.ts';
import {
  declaredOutputNames,
  manifestOf,
  outputName,
} from './detect-publish-state.ts';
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
 Read a repository file as text.

 @param path - repository-relative path
 @returns the file's text
 */
async function readRepositoryFile(path: string): Promise<string> {
  return await readFile(
    join(
      root,
      path
    ),
    'utf8'
  );
}

/**
 The registry this package ships, which the workflow's choices and paths match.
 */
const registry: CrateRegistry = await loadCrateRegistry({
  packageDirectory: join(
    root,
    'package',
    'crate-release',
    'cli'
  ),
  readText: async function readText(path) {
    return await readFile(
      path,
      'utf8'
    );
  },
});

/**
 The crates of the registry, in the order the registry lists them.
 */
const crateNames = registryCrateNames(registry);

/**
 Lines of the publish workflow.
 */
const publishLines = (await readRepositoryFile(`.github/workflows/${defaultWorkflow}`)).split('\n');

/**
 The whole publish workflow as one text.
 */
const publishText = publishLines.join('\n');

/**
 Every job of the publish workflow.
 */
const jobs = jobBlocks(publishLines);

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
 A step line without its indentation and without the dash that starts the step.

 @param line - one line of a step

 @returns the line as a key and value
 */
function withoutDash(line: string): string {
  const trimmed = line.trim();
  return trimmed.startsWith('- ') ? trimmed.slice('- '.length) : trimmed;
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
  const line = step.map(withoutDash)
    .find(function hasKey(candidate) {
      return candidate.startsWith(`${key}:`);
    });
  return line === undefined ? '' : line.slice(key.length + 1)
    .trim();
}

/**
 The jobs whose id is, or ends with, a suffix.

 @param suffix - end of the job id

 @returns the jobs in file order
 */
function jobsEnding(suffix: string): readonly JobBlock[] {
  return jobs.filter(function endsWithSuffix(job) {
    return (job.id === suffix) || job.id.endsWith(`-${suffix}`);
  });
}

/**
 The crate whose crate directory a job's steps run in.

 @param job - a job that runs cargo

 @returns the crate name of the registry

 @throws Error when the job's steps name no single directory, or a directory the registry does not name
 */
function crateOfWorkDirectory(job: JobBlock): string {
  /**
   The directories the job's steps run in.
   */
  const directories = [...new Set(stepBlocks(job.lines).map(function workingDirectory(step) {
    return stepValue({
      step,
      key: 'working-directory'
    });
  }).filter(function isNamed(directory) {
    return directory !== '';
  }))];
  if (directories.length !== 1)
    throw new Error(`${job.id} runs its steps in ${String(directories.length)} directories, so this test cannot tell which crate it publishes`);
  /**
   The crate whose crate directory that is.
   */
  const crate = crateNames.find(function worksIn(candidate) {
    return registry.get(candidate)
      ?.crateDirectory === directories[0];
  });
  if (crate === undefined)
    throw new Error(`${job.id} works in ${String(directories[0])}, which is no crate directory of the registry`);
  return crate;
}

/**
 The `needs` entries a job declares.

 @param job - one job

 @returns the job ids, in the order written
 */
function needsOf(job: JobBlock): readonly string[] {
  /**
   Position of the needs declaration, which is one line of the job.
   */
  const at = job.lines.findIndex(function isNeeds(line) {
    return line.startsWith('    needs:');
  });
  if (at === (-1))
    return [];
  /**
   The declaration without its key, on its own line.
   */
  const first = (job.lines[at] ?? '').slice('    needs:'.length)
    .trim();
  if (!first.startsWith('['))
    return first === '' ? [] : [first];
  /**
   The list as written, which the formatter may wrap over several lines, joined back into one.
   */
  const written = job.lines.slice(at)
    .join(' ')
    .slice('    needs:'.length)
    .trim();
  /**
   Where the list ends.
   */
  const end = written.indexOf(']');
  return written.slice(
    1,
    end === (-1) ? written.length : end
  ).split(',')
    .map(function trimmed(entry) {
      return entry.trim();
    })
    .filter(function named(entry) {
      return entry !== '';
    });
}

/**
 The `if` a job itself runs under, which sits in the file's own indentation.

 @param job - one job

 @returns the condition, or an empty text when it has none
 */
function jobCondition(job: JobBlock): string {
  return (job.lines.find(function isJobCondition(line) {
    return line.startsWith('    if:');
  }) ?? '').slice('    if:'.length)
    .trim();
}

/**
 Every `needs.<job>.outputs.<name>` the workflow names.

 Every reference is spelled `needs.` then a job id then `.outputs.` then an output name, so one index scan reads
 each of them without a pattern to match.

 @returns the references, each as the job id and the output name
 */
function outputReferences(): readonly (readonly [
  string,
  string,
])[] {
  /**
   The workflow's lines, each scanned on its own.
   */
  const references: [string, string][] = [];
  for (const line of publishLines) {
    // A reference in a comment is documentation, not a name the workflow reads.
    if (line.trim()
      .startsWith('#'))
      continue;
    /**
     Position of the next reference on this line.
     */
    let at = line.indexOf('needs.');
    while (at !== (-1)) {
      /**
       The text from the reference's first character.
       */
      const from = line.slice(at + 'needs.'.length);
      /**
       Where the job id ends.
       */
      const jobEnd = from.indexOf('.outputs.');
      if (jobEnd !== (-1)) {
        /**
         The output name after `.outputs.`, which ends at the first character that is neither a letter, a digit, an
         underscore nor a hyphen.
         */
        const nameStart = jobEnd + '.outputs.'.length;
        /**
         Position of the character that ends the name.
         */
        const nameEnd = from.slice(nameStart)
          .split('')
          .findIndex(function endsName(character) {
            return !('abcdefghijklmnopqrstuvwxyz0123456789_-'.includes(character));
          });
        /**
         The end of the name, which is the end of the text when nothing follows it.
         */
        const stop = nameEnd === (-1) ? from.length : nameStart + nameEnd;
        references.push([
          from.slice(0, jobEnd),
          from.slice(nameStart, stop),
        ]);
      }
      at = line.indexOf(
        'needs.',
        at + 'needs.'.length
      );
    }
  }
  return references;
}

//endregion Reading the workflow

//region The jobs this test reads

/**
 The detect jobs of the workflow: the single `detect` job, and any job per crate that is left over.
 */
const detectJobs = jobs.filter(function isDetect(job) {
  return (job.id === 'detect') || job.id.endsWith('-detect');
});

/**
 The one `detect` job.
 */
const detectJob = jobs.find(function isTheDetect(job) {
  return job.id === 'detect';
});

/**
 The step of the detect job that runs the program.
 */
const detectStep = stepBlocks(detectJob?.lines ?? [])
  .find(function isDetectStep(step) {
    return stepValue({
      step,
      key: 'id'
    }) === 'detect';
  });

/**
 The script the detect step runs.
 */
const detectScript = (runScripts(detectStep ?? [])[0] ?? []).join('\n');

/**
 The jobs that publish a crate to crates.io, whose id ends with `publish-crate`.
 */
const publishJobs = jobsEnding('publish-crate');

/**
 The jobs that create a GitHub release.
 */
const releaseJobs = jobsEnding('create-release');

/**
 The crate each publish chain belongs to, by the prefix of its job ids: `chromapm-` for `chromapm-publish-crate`, empty for the
 crate whose jobs carry no prefix.
 */
const crateOfPrefix = new Map(publishJobs.map(function crateOfJob(job) {
  return [
    job.id.slice(
      0,
      job.id.length - 'publish-crate'.length
    ),
    crateOfWorkDirectory(job),
  ];
}));

/**
 Words that mark a step as one that touches crates.io.
 */
const cratesIOMarkers: readonly string[] = [
  'crates.io',
  'cargo publish',
  'cargo package',
  'crates-io-auth',
];

/**
 Whether a step touches crates.io.

 @param step - lines of the step

 @returns true for a step that must not run for a version that never goes to crates.io
 */
function touchesCratesIo(step: readonly string[]): boolean {
  return cratesIOMarkers.some(function appearsInStep(marker) {
    return stepText(step)
      .includes(marker);
  });
}

//endregion The jobs this test reads

await describe({
  name: 'the publish workflow decides every crate in one detect job',
  children: [
    //region One detect job for the whole registry

    describe({
      name: 'one detect job',
      children: [
        it({
          name: 'has exactly one detect job, and no job per crate',
          fn: async () => {
            expect(detectJobs.map(function idOf(job) {
              return job.id;
            })).toEqual(['detect']);
            // The control: the reader found the file's jobs, so an empty answer above means one detect job rather
            // than a file this test could not read.
            expect(jobs.length).toBeGreaterThan(crateNames.length);
          },
        }),
        it({
          name: 'runs the repository\'s own tested program, not a script of the workflow',
          fn: async () => {
            expect(detectScript).toContain(`node ${detectProgramPath}`);
            /**
             The detect job starts the checked-in entry point.
             */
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
            /**
             The steps of the job, in order.
             */
            const steps = stepBlocks(detectJob?.lines ?? []);
            /**
             Position of the step that runs the program.
             */
            const runsAt = steps.findIndex(function isDetectStep(step) {
              return stepValue({
                step,
                key: 'id'
              }) === 'detect';
            });
            /**
             Position of the step that installs Node.
             */
            const setsUpAt = steps.findIndex(function isSetup(step) {
              return stepText(step)
                .includes('./.github/actions/task-cli-setup');
            });
            expect(runsAt).toBeGreaterThan(-1);
            expect(setsUpAt).toBeGreaterThan(-1);
            expect(setsUpAt).toBeLessThan(runsAt);
          },
        }),
        it({
          name: 'declares one output per fact of every crate of the registry, and the two that report a failed crate',
          fn: async () => {
            /**
             The lines of the job's `outputs:` block, which ends at its steps.
             */
            const lines = detectJob?.lines ?? [];
            /**
             Position of the outputs key.
             */
            const outputsAt = lines.findIndex(function isOutputs(line) {
              return line.trim() === 'outputs:';
            });
            /**
             Position of the line after the outputs block, which is the steps key at the job's own indentation.
             */
            const endsAt = lines.findIndex(function isSteps(line, index) {
              return (index > outputsAt) && (line === '    steps:');
            });
            /**
             The output names the job declares, in the order written.
             */
            const declared = lines.slice(outputsAt + 1, endsAt)
              .map(function named(line) {
                /**
                 The line without the six spaces that indent an entry of the block, up to its colon.
                 */
                const trimmed = line.trim();
                return trimmed.slice(
                  0,
                  trimmed.indexOf(':'),
                );
              })
              .filter(function isName(name) {
                return name !== '';
              });
            expect(declared).toEqual(declaredOutputNames(registry));
          },
        }),
        it({
          name: 'declares every output name the workflow reads, so a name that the job does not declare cannot read as an empty text',
          fn: async () => {
            /**
             The names the job declares.
             */
            const declared = new Set(declaredOutputNames(registry));
            /**
             The names the workflow reads but the job does not declare.
             */
            const undeclared = outputReferences()
              .filter(function readsDetect([job, name]) {
                return (job === 'detect') && (!declared.has(name));
              })
              .map(function spelled([, name]) {
                return name;
              });
            expect(undeclared).toEqual([]);
          },
        }),
        it({
          name: 'reads no per-crate detect job\'s outputs, because no job per crate is left',
          fn: async () => {
            expect([...new Set(outputReferences().map(function jobOf([job]) {
              return job;
            }).filter(function isPerCrateDetect(job) {
              return job.endsWith('-detect');
            }))]).toEqual([]);
          },
        }),
        it({
          name: 'fails the run for a crate whose detection failed, in a job of its own, so no other crate\'s chain is skipped',
          fn: async () => {
            /**
             The job that reports the failure.
             */
            const reporting = jobs.filter(function isReporter(job) {
              return jobCondition(job)
                .includes(`needs.detect.outputs.${detectionOutputFields.failed}`);
            });
            expect(reporting.map(function idOf(job) {
              return job.id;
            })).toHaveLength(1);
            /**
             The reporting job.
             */
            const [reporter] = reporting;
            expect(needsOf(reporter ?? {
              id: '',
              lines: [],
            })).toEqual(['detect']);
            /**
             The scripts of that job.
             */
            const scripts = stepBlocks(reporter?.lines ?? [])
              .flatMap(function scriptOf(step) {
                return runScripts(step);
              })
              .map(function joined(lines) {
                return lines.join('\n');
              })
              .join('\n');
            expect((reporter?.lines ?? []).join('\n'))
              .toContain(`needs.detect.outputs.${detectionOutputFields.errors}`);
            expect(scripts).toContain('exit 1');
            // Nothing needs that job, so its failure ends the run and skips no other chain.
            expect(needsOf(jobs.find(function isLater(job) {
              return needsOf(job)
                .includes(reporter?.id ?? 'detect-failed');
            }) ?? {
              id: '',
              lines: [],
            })).toEqual([]);
          },
        }),
        it({
          name: 'starts every publish, build and release job from that one detect job',
          fn: async () => {
            /**
             The jobs that read a detection.
             */
            const gated = jobs.filter(function readsDetection(job) {
              return job.lines.join('\n')
                .includes('needs.detect.outputs.');
            });
            expect(gated.length).toBeGreaterThan(crateNames.length);
            expect(jobs.flatMap(function needsAnotherDetection(job) {
              return needsOf(job)
                .filter(function isPerCrateDetect(need) {
                  return need.endsWith('-detect') && (need !== 'detect');
                });
            })).toEqual([]);
          },
        }),
      ],
    }),

    //endregion One detect job for the whole registry

    //region The publish and release jobs

    describe({
      name: 'the publish and release jobs',
      children: [
        it({
          name: 'covers every crate of the registry with one publish-crate job that works in its crate directory',
          fn: async () => {
            expect(publishJobs.map(crateOfWorkDirectory)
              .toSorted()).toEqual(crateNames.toSorted());
          },
        }),
        it({
          name: 'gates each crates.io step of a publish-crate job on the detection of its own crate',
          fn: async () => {
            /**
             One line per step that touches crates.io and does not read its own crate's decision.
             */
            const ungated: string[] = [];
            /**
             Steps that touch crates.io, so the comparison below ran on something.
             */
            let gated = 0;
            for (const job of publishJobs) {
              /**
               The crate this job publishes.
               */
              const crate = crateOfWorkDirectory(job);
              /**
               The decision of that crate, as the workflow spells it.
               */
              const gate = `needs.detect.outputs.${outputName({
                crate,
                field: publishStateFields.goesToCratesIo
              })} == 'true'`;
              for (const step of stepBlocks(job.lines)) {
                if (!touchesCratesIo(step))
                  continue;
                gated += 1;
                if (!stepValue({
                  step,
                  key: 'if'
                }).includes(gate))
                  ungated.push(`${job.id}: ${step[0] ?? ''}`);
              }
            }
            expect(ungated).toEqual([]);
            expect(gated).toBeGreaterThan(crateNames.length);
          },
        }),
        it({
          name: 'Git and shadow archive releases skip the registry checkout, toolchain and caches but still report the decision',
          fn: async () => {
            /**
             Each publication remains a successful dependency of the archive jobs.
             Only its notice should run when its version stays off crates.io.
             */
            const wrong: string[] = [];
            for (const job of publishJobs) {
              /** The package whose registry decision must control every step. */
              const crate = crateOfWorkDirectory(job);
              if ((crate !== 'monochromatic-git-policy-cli') && (!crate.endsWith('-shadow')))
                continue;
              /** Use the detector's own name so a different crate's result cannot authorize this job. */
              const decision = `needs.detect.outputs.${outputName({
                crate,
                field: publishStateFields.goesToCratesIo
              })}`;
              /** A real step keeps the release independent of how a runner treats a job with all its steps skipped. */
              let explained = false;
              for (const step of stepBlocks(job.lines)) {
                /** A notice needs no checkout or toolchain. */
                const notice = stepValue({
                  step,
                  key: 'run'
                }).startsWith('echo "::notice::');
                /** The upload steps can also depend on the branch or on a dry run. */
                const condition = stepValue({
                  step,
                  key: 'if'
                });
                if (!condition.includes(`${decision} == '${notice ? 'false' : 'true'}'`))
                  wrong.push(`${job.id}: ${step[0] ?? ''}`);
                if (notice)
                  explained = true;
              }
              if (!explained)
                wrong.push(`${job.id}: missing notice`);
            }
            expect(wrong).toEqual([]);
          },
        }),
        it({
          name: 'waits for another crate\'s publish chain through that crate\'s detection, never through whether it publishes',
          fn: async () => {
            /**
             One line per clause that reads another crate\'s publish decision where it means whether its chain ran.
             */
            const wrong: string[] = [];
            /**
             Jobs that wait for another crate\'s chain, so the check below ran on something.
             */
            let waiting = 0;
            for (const job of publishJobs) {
              /**
               The crate this job publishes.
               */
              const own = crateOfWorkDirectory(job);
              /**
               The job's own text, which every clause of its condition sits in.
               */
              const text = job.lines.join('\n');
              for (const crate of crateNames) {
                if (crate === own)
                  continue;
                for (const field of [
                  publishStateFields.shouldPublish,
                  publishStateFields.version,
                  publishStateFields.goesToCratesIo,
                ]) {
                  const name = outputName({
                    crate,
                    field
                  });
                  if (text.includes(`needs.detect.outputs.${name}`))
                    wrong.push(`${job.id} reads ${name}, which is another crate's ${field}`);
                }
                if (text.includes(`needs.detect.outputs.${outputName({
                  crate,
                  field: publishStateFields.detected
                })}`))
                  waiting += 1;
              }
            }
            expect(wrong).toEqual([]);
            // The two publish jobs whose crate reads a library published in the same run wait on that chain.
            expect(waiting).toBeGreaterThan(0);
          },
        }),
        it({
          name: 'never gates a publish-crate job as a whole, because a skipped job would skip the GitHub release that needs it',
          fn: async () => {
            expect(publishJobs.filter(function gatesJob(job) {
              return jobCondition(job)
                .includes(publishStateFields.goesToCratesIo);
            }).map(function idOf(job) {
              return job.id;
            })).toEqual([]);
          },
        }),
        it({
          name: 'queries crates.io before every upload, so a re-run to rebuild the release binaries never fails on a duplicate upload',
          fn: async () => {
            /**
             One line per upload that does not ask crates.io about the version first.
             */
            const unguarded: string[] = [];
            /**
             Uploads that are not a dry run.
             */
            let uploads = 0;
            for (const job of publishJobs)
              for (const step of stepBlocks(job.lines)) {
                /**
                 The step's script.
                 */
                const script = (runScripts(step)[0] ?? []).join('\n');
                if (!script.includes('cargo publish'))
                  continue;
                if (script.includes('--dry-run'))
                  continue;
                uploads += 1;
                if (!(script.includes('crates.io/api/v1/crates/') && script.includes('already on crates.io')))
                  unguarded.push(`${job.id}: ${script.split('\n')[0] ?? ''}`);
              }
            expect(unguarded).toEqual([]);
            expect(uploads).toBe(crateNames.length);
          },
        }),
        it({
          name: 'tells every GitHub release whether its crate is on crates.io, from the one detect job',
          fn: async () => {
            expect(releaseJobs.length).toBeGreaterThan(0);
            for (const job of releaseJobs) {
              /**
               The prefix of the job's crate, which the crate's publish-crate job carries too.
               */
              const prefix = job.id.slice(
                0,
                job.id.length - 'create-release'.length
              );
              /**
               The crate whose release this job creates.
               */
              const crate = crateOfPrefix.get(prefix);
              expect(crate).toBeDefined();
              /**
               The step that creates the release.
               */
              const creating = stepBlocks(job.lines)
                .filter(function createsRelease(step) {
                  return stepText(step)
                    .includes('gh release create');
                });
              expect(creating.map(function idOf() {
                return job.id;
              })).toEqual([job.id]);
              expect(stepText(creating[0] ?? []))
                .toContain(`GOES_TO_CRATES_IO: \${{ needs.detect.outputs.${outputName({
                  crate: crate ?? '',
                  field: publishStateFields.goesToCratesIo
                })} }}`);
            }
          },
        }),
      ],
    }),

    //endregion The publish and release jobs

    //region The inputs the workflow and the registry share

    describe({
      name: 'the inputs the workflow shares with the registry',
      children: [
        it({
          name: 'starts a push that changes any crate\'s manifest, and no other path',
          fn: async () => {
            /**
             The paths the push trigger watches: every trigger entry is a dash and a single-quoted path.
             */
            const watched = publishLines
              .map(function pathOf(line) {
                return line.trim();
              })
              .filter(function isPath(trimmed) {
                return trimmed.startsWith('- \'') && trimmed.endsWith('\'');
              })
              .map(function quoted(trimmed) {
                return trimmed.slice('- \''.length, -'\''.length);
              });
            expect(watched.toSorted()).toEqual(crateNames.map(function manifestOfCrate(crate) {
              /**
               The crate's registry entry.
               */
              const entry = registry.get(crate);
              if (entry === undefined)
                throw new Error(`no registry entry for ${crate}`);
              return manifestOf(entry);
            }).toSorted());
          },
        }),
        it({
          name: 'offers every crate of the registry as a dispatch choice, and no other crate',
          fn: async () => {
            /**
             The dispatch choices, which the block after `options:` lists.
             */
            const optionsAt = publishLines.findIndex(function isOptions(line) {
              return line.trim() === 'options:';
            });
            expect(optionsAt).toBeGreaterThan(-1);
            /**
             The choices below it, each one dash and a name, up to the next key of the input.
             */
            const choices = publishLines.slice(optionsAt + 1)
              .slice(0, publishLines.slice(optionsAt + 1)
                .findIndex(function endsChoices(line) {
                  return (line.trim() !== '') && (!line.trim()
                    .startsWith('- '));
                }))
              .map(function nameOf(line) {
                return line.trim()
                  .slice('- '.length);
              });
            expect(choices.toSorted()).toEqual(crateNames.toSorted());
            // The order is the workflow's own, which a runbook's dispatch examples follow; only the set is pinned.
            expect(choices).toContain('forbidden-strings');
          },
        }),
      ],
    }),

    //endregion The inputs the workflow and the registry share
  ],
});

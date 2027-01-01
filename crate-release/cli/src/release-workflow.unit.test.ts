import {
  existsSync,
  statSync,
} from 'node:fs';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  defaultReleaseHost,
  defaultWorkflow,
  lockFileName,
  manifestFileName,
  maximumShaLength,
  publishReleaseCommitInput,
  registryFileName,
  publishJobNames,
  releaseBranchOutput,
  releaseCommitOutput,
  requiredJobName,
  releaseHosts,
  releaseWorkflow,
  releaseWorkflowInputs,
  releaseWorkflowName,
} from './constants.ts';
import {
  loadCrateRegistry,
  registryCrateNames,
} from './crate-registry.ts';
import { readRepositoryReleaseFiles } from './repository-release-files.ts';
import { commitPaths } from './release-steps.ts';
import { findRepositoryRoot } from './repository-root.ts';
import {
  blockBelow,
  indentOf,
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
 The repository snapshot whose pin files and lock directories the tests check.
 */
const repositoryFiles = await readRepositoryReleaseFiles({ root });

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
 Read the quoted string values of one TOML table in a manifest.

 @param lines - manifest lines
 @param header - table header, brackets included
 @returns the values by key; empty when the table is absent
 */
function tableValues({
  lines,
  header,
}: {
  readonly lines: readonly string[];
  readonly header: string;
}): ReadonlyMap<string, string> {
  const at = lines.findIndex(function isHeader(line) {
    return line.trim() === header;
  });
  if (at === (-1))
    return new Map();
  const values = new Map<string, string>();
  for (let index = at + 1; index < lines.length; index++) {
    const trimmed = lines[index]?.trim() ?? '';
    if (trimmed.startsWith('['))
      break;
    if ((trimmed === '') || trimmed.startsWith('#'))
      continue;
    const equals = trimmed.indexOf('=');
    if (equals === (-1))
      continue;
    const key = trimmed.slice(0, equals)
      .trim();
    const raw = trimmed.slice(equals + 1)
      .trim();
    if (raw.startsWith('"') && raw.endsWith('"') && (raw.length >= 2))
      values.set(key, raw.slice(1, -1));
  }
  return values;
}

/**
 The registry this package ships.
 */
const registry = await loadCrateRegistry({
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
 Lines of the release workflow.
 */
const releaseLines = (await readRepositoryFile(`.github/workflows/${releaseWorkflow}`)).split('\n');

/**
 Lines of the publish workflow.
 */
const publishLines = (await readRepositoryFile(`.github/workflows/${defaultWorkflow}`)).split('\n');

/**
 The host of the release workflow: the one that is not a developer machine.
 */
const runnerHost = releaseHosts.find(function isNotLocal(host) {
  return host !== defaultReleaseHost;
}) ?? defaultReleaseHost;

/**
 Remove one pair of surrounding quotes from a YAML scalar.

 @param scalar - the scalar as written
 @returns the scalar without its quotes
 */
function unquoted(scalar: string): string {
  const quote = scalar.at(0);
  return ((quote === '\'') || (quote === '"')) && scalar.endsWith(quote) && (scalar.length > 1) ? scalar.slice(
    1,
    -1
  ) : scalar;
}

/**
 List the `options` of a `choice` input of the `workflow_dispatch` trigger.

 The workflow files are written in block style, so the reader follows indentation: the input's key, then its `options:`
 key, then the `- value` lines that follow it, which may sit at the indentation of the key.

 @param lines - workflow file lines
 @param input - input name
 @returns the listed options, or an empty list when the input has none
 */
function choiceOptions({
  lines,
  input,
}: {
  readonly lines: readonly string[];
  readonly input: string;
}): readonly string[] {
  const dispatch = lines.findIndex(function isDispatch(line) {
    return line.trim() === 'workflow_dispatch:';
  });
  const inputAt = lines.findIndex(function isInput(line, index) {
    return (index > dispatch) && (line.trim() === `${input}:`);
  });
  if ((dispatch === (-1)) || (inputAt === (-1)))
    return [];
  const inputBlock = blockBelow({
    lines,
    at: inputAt,
    stopsAt: indentOf(lines[inputAt] ?? '') + 1
  });
  const optionsAt = inputBlock.findIndex(function isOptions(line) {
    return line.trim() === 'options:';
  });
  if (optionsAt === (-1))
    return [];
  const below = blockBelow({
    lines: inputBlock,
    at: optionsAt,
    stopsAt: indentOf(inputBlock[optionsAt] ?? '')
  });
  const firstOther = below.findIndex(function isNotItem(line) {
    return !line.trim()
      .startsWith('- ');
  });
  return (firstOther === (-1) ? below : below.slice(
    0,
    firstOther
  ))
    .map(function value(line) {
      return unquoted(line.trim()
        .slice(2));
    });
}

/**
 Read the first `version = "..."` of a manifest, which is the one the publish workflow reads.

 @param manifest - manifest text
 @returns the version
 */
function versionOf(manifest: string): string {
  const line = manifest.split('\n')
    .find(function isVersion(candidate) {
      return candidate.startsWith('version = "');
    });
  if (line === undefined)
    throw new Error('the manifest holds no version');
  return line.slice(
    'version = "'.length,
    line.lastIndexOf('"')
  );
}

/**
 Count the lines of a file that hold exactly some text once trimmed.

 @param lines - file lines
 @param text - text a trimmed line must equal
 @returns how many lines match
 */
function countLines({
  lines,
  text,
}: {
  readonly lines: readonly string[];
  readonly text: string;
}): number {
  return lines.filter(function isText(line) {
    return line.trim() === text;
  }).length;
}

/**
 The `concurrency` block of a workflow file, without blank lines.

 @param lines - workflow file lines
 @returns the keys of the block, each with its indentation
 */
function concurrencyBlock({ lines }: { readonly lines: readonly string[] }): readonly string[] {
  const at = lines.indexOf('concurrency:');
  if (at === (-1))
    throw new Error('the workflow has no concurrency block');
  return blockBelow({ lines, at, stopsAt: 1 })
    .filter(function isNotBlank(line) {
      return line.trim() !== '';
    });
}

/**
 The value a `concurrency` block gives to one of its keys.

 @param block - keys of the block, as `concurrencyBlock` returns them
 @param name - key whose value is wanted
 @returns the value after the colon
 */
function concurrencyValue({
  block,
  name,
}: {
  readonly block: readonly string[];
  readonly name: string;
}): string {
  const line = block.find(function isSetting(candidate) {
    return candidate.trimStart()
      .startsWith(`${name}:`);
  });
  if (line === undefined)
    throw new Error(`the concurrency block has no ${name} key`);
  return line.trimStart()
    .slice(name.length + 1)
    .trim();
}

/**
 Delimiters of the one conditional `group:` expression both release workflows write: a switch input selects a group
 named for a value input, and every other run selects one literal group.
 */
const groupExpressionDelimiters = {
  open: '${{ ',
  close: ' }}',
  and: ' && ',
  or: ' || ',
  formatOpen: 'format(\'',
  argument: '\', ',
  formatClose: ')',
  input: 'inputs.',
  placeholder: '{0}',
  quote: '\'',
} as const;

/**
 Read the parts of such an expression.

 GitHub evaluates the expression itself; this reader accepts only the conditional shape above, so a workflow writing
 another shape fails a test with its expression instead of passing unread.

 @param expression - `group:` value of a `concurrency` block
 @returns the switch input, the group prefix, the input the prefix interpolates and the literal group
 */
function groupExpressionParts({ expression }: { readonly expression: string }): {
  readonly switchInput: string;
  readonly prefix: string;
  readonly argumentInput: string;
  readonly literal: string;
} {
  const { open, close, and, or, formatOpen, argument, formatClose, input, placeholder, quote } = groupExpressionDelimiters;
  const unreadable = new Error(`the concurrency group is not the conditional expression this test reads: ${expression}`);
  const isWrapped = expression.startsWith(open) && expression.endsWith(close);
  if (!isWrapped)
    throw unreadable;
  const inner = expression.slice(open.length, expression.length - close.length);
  const switchAt = inner.indexOf(and);
  const literalAt = inner.lastIndexOf(or);
  const hasTwoBranches = (switchAt !== (-1)) && (literalAt > switchAt);
  if (!hasTwoBranches)
    throw unreadable;
  const switchName = inner.slice(0, switchAt);
  const selected = inner.slice(switchAt + and.length, literalAt);
  const literal = inner.slice(literalAt + or.length);
  const argumentAt = selected.indexOf(argument);
  const selects = switchName.startsWith(input)
    && selected.startsWith(formatOpen)
    && selected.endsWith(formatClose)
    && (argumentAt !== (-1));
  if (!selects)
    throw unreadable;
  // The run that does not switch waits in one literal group, or in a group of its own crate as the switched one does.
  const isFormatted = literal.startsWith(formatOpen) && literal.endsWith(formatClose) && literal.includes(argument);
  const isQuoted = literal.startsWith(quote) && literal.endsWith(quote);
  if ((!isQuoted) && (!isFormatted))
    throw unreadable;
  const prefix = selected.slice(formatOpen.length, argumentAt);
  const argumentName = selected.slice(argumentAt + argument.length, selected.length - formatClose.length);
  if (!prefix.endsWith(placeholder))
    throw unreadable;
  if (!argumentName.startsWith(input))
    throw unreadable;
  return {
    switchInput: switchName.slice(input.length),
    prefix,
    argumentInput: argumentName.slice(input.length),
    literal: isQuoted
      ? literal.slice(quote.length, literal.length - quote.length)
      : literal.slice(formatOpen.length, literal.indexOf(argument)),
  };
}

/**
 The concurrency group a dispatch gets, worked out from such an expression.

 @param expression - `group:` value of a `concurrency` block
 @param inputs - values of the workflow's inputs, by input name
 @returns the group the run waits in
 */
function evaluatedGroup({
  expression,
  inputs,
}: {
  readonly expression: string;
  readonly inputs: Readonly<Record<string, boolean | string>>;
}): string {
  const { switchInput, prefix, argumentInput, literal } = groupExpressionParts({ expression });
  const switched = inputs[switchInput];
  const chosen = inputs[argumentInput];
  if ((typeof switched) !== 'boolean')
    throw new Error(`the values given for this dispatch hold no boolean input named ${switchInput}: ${expression}`);
  if ((typeof chosen) !== 'string')
    throw new Error(`the values given for this dispatch hold no text input named ${argumentInput}: ${expression}`);
  return (switched ? prefix : literal).replace(groupExpressionDelimiters.placeholder, chosen);
}

/**
 Whether a whitespace-separated word of a workflow script names a file of the repository.

 @param token - one word of a script line

 @returns true when the word names a file of the repository
 */
function namesAFileOfTheRepository(token: string): boolean {
  /**
   The word without quotes.
   */
  const word = unquoted(token);
  /**
   The word without a leading `./`.
   */
  const candidate = word.startsWith('./') ? word.slice(2) : word;
  if ((candidate === '') || candidate.startsWith('-') || candidate.startsWith('/') || candidate.includes('$'))
    return false;
  /**
   The path under the repository root.
   */
  const path = join(
    root,
    candidate
  );
  return existsSync(path) && statSync(path)
    .isFile();
}

/**
 Jobs that run a file of the repository in a step before a checkout of the repository stands.

 @param lines - workflow file lines

 @returns ids of the jobs in file order
 */
function jobsRunningRepositoryFileBeforeCheckout({ lines }: { readonly lines: readonly string[] }): readonly string[] {
  /**
   Ids of the jobs found.
   */
  const offenders: string[] = [];
  for (const job of jobBlocks(lines)) {
    /**
     Whether a checkout step has stood earlier in this job.
     */
    let checkedOut = false;
    for (const step of stepBlocks(job.lines)) {
      if (checkedOut)
        continue;
      if (step.some(function isCheckout(line) {
        return line.trim()
          .startsWith('uses: actions/checkout@');
      })) {
        checkedOut = true;
        continue;
      }
      /**
       Every word of the step's scripts.
       */
      const words = runScripts(step)
        .flat()
        .flatMap(function split(line) {
          return line.trim()
            .split(' ')
            .filter(function nonBlank(word) {
              return word !== '';
            });
        });
      /**
       Whether the step runs a file of the repository itself or through a local action.
       */
      const runsRepositoryFile = words.some(function namesFile(word) {
        return namesAFileOfTheRepository(word);
      }) || step.some(function isLocalAction(line) {
        return line.trim()
          .startsWith('uses: ./');
      });
      if (runsRepositoryFile) {
        offenders.push(job.id);
        break;
      }
    }
  }
  return offenders;
}

/**
 The concurrency group a crate's dispatch of a workflow gets.

 @param expression - `group:` value of the workflow's `concurrency` block
 @param crate - crate the dispatch names
 @param dryRun - whether the dispatch is a dry run
 @returns the group the run waits in
 */
function groupForCrate({
  expression,
  crate,
  dryRun,
}: {
  readonly expression: string;
  readonly crate: string;
  readonly dryRun: boolean;
}): string {
  return evaluatedGroup({
    expression,
    inputs: {
      [releaseWorkflowInputs.dryRun]: dryRun,
      [releaseWorkflowInputs.crate]: crate,
    },
  });
}

await describe({
  name: 'the release workflow and the registry',
  children: [
    describe({
      name: choiceOptions.name,
      children: [
        it({
          name: 'lists the options of a choice input in order and stops at the next key',
          fn: async () => {
            const lines = [
              'on:',
              '  workflow_dispatch:',
              '    inputs:',
              '      crate:',
              '        type: choice',
              '        options:',
              '        - a',
              '        - \'b\'',
              '        default: a',
              '      other:',
              '        options:',
              '        - z',
            ];
            expect(choiceOptions({ lines, input: 'crate' })).toEqual(['a', 'b']);
            expect(choiceOptions({ lines, input: 'other' })).toEqual(['z']);
          },
        }),
        it({
          name: 'lists nothing for an input that is missing or has no options',
          fn: async () => {
            const lines = ['on:', '  workflow_dispatch:', '    inputs:', '      crate:', '        type: string'];
            expect(choiceOptions({ lines, input: 'crate' })).toEqual([]);
            expect(choiceOptions({ lines, input: 'nope' })).toEqual([]);
            expect(choiceOptions({ lines: ['name: x'], input: 'crate' })).toEqual([]);
          },
        }),
        it({
          name: 'reads the crate choices of the real publish workflow, so the other tests compare something',
          fn: async () => {
            const options = choiceOptions({ lines: publishLines, input: 'crate' });
            expect(options.length).toBeGreaterThan(5);
            expect(options).toContain(registryCrateNames(registry)[0] ?? '');
          },
        }),
      ],
    }),
    describe({
      name: runScripts.name,
      children: [
        it({
          name: 'collects block scripts and one-line scripts and stops at the next key',
          fn: async () => {
            const lines = [
              'steps:',
              '- name: a',
              '  run: |',
              '    one',
              '',
              '    two',
              '  env:',
              '    X: 1',
              '- name: b',
              '  run: three',
            ];
            expect(runScripts(lines)).toEqual([['one', 'two'], ['three']]);
          },
        }),
      ],
    }),
    describe({
      name: 'crate choices',
      children: [
        it({
          name: 'the release workflow offers exactly the crates of the registry, in its order',
          fn: async () => {
            expect(choiceOptions({ lines: releaseLines, input: releaseWorkflowInputs.crate })).toEqual(
              registryCrateNames(registry),
            );
          },
        }),
        it({
          name: 'the publish workflow can be dispatched for every crate of the registry',
          fn: async () => {
            const publishable = choiceOptions({ lines: publishLines, input: releaseWorkflowInputs.crate });
            for (const name of registryCrateNames(registry))
              expect(publishable).toContain(name);
          },
        }),
      ],
    }),
    describe({
      name: 'release archives of the registry',
      children: [
        it({
          name: 'build every GNU Linux archive on the named Ubuntu 24.04 runner of its architecture, which sets its glibc floor',
          fn: async () => {
            const gnu = [...registry.values()].flatMap(function gnuBuilds(entry) {
              return (entry.publishSettings.githubRelease?.builds ?? []).filter(function isGnu({ target }) {
                return target.endsWith('-linux-gnu');
              });
            });
            // The control: the registry has GNU builds, so an empty answer below is not an empty question.
            expect(gnu.length).toBeGreaterThan(0);
            expect(gnu.filter(function moved({
              target,
              runner,
            }) {
              return runner !== (target.startsWith('x86_64') ? 'ubuntu-24.04' : 'ubuntu-24.04-arm');
            })).toEqual([]);
          },
        }),
      ],
    }),
    describe({
      name: 'registry entries against the repository',
      children: registryCrateNames(registry)
        .map(function entryCase(name) {
          const entry = registry.get(name);
          if (entry === undefined)
            throw new Error(`${name} vanished from the registry`);
          const manifestPath = `${entry.crateDirectory}/${manifestFileName}`;
          const files = repositoryFiles.filesOf({
            crateName: name,
            crateDirectory: entry.crateDirectory,
          });
          return describe({
            name,
            children: [
              it({
                name: `${registryFileName} names the crate's own manifest`,
                fn: async () => {
                  const lines = (await readRepositoryFile(manifestPath)).split('\n');
                  expect(lines).toContain(`name = "${name}"`);
                },
              }),
              it({
                name: 'every path the release commits exists, because a commit names its paths',
                fn: async () => {
                  const version = versionOf(await readRepositoryFile(manifestPath));
                  const paths = commitPaths({
                    root,
                    crateName: name,
                    crateDirectory: entry.crateDirectory,
                    scope: entry.scope,
                    from: version,
                    to: '99.99.99',
                    note: 'n',
                    pinFiles: files.pinFiles,
                    checkBins: entry.checkBins,
                    lockDirectories: files.lockDirectories,
                    host: 'runner',
                    memoryMax: '1G',
                    cpuQuota: '100%',
                    tasksMax: '64',
                    unitName: 'u',
                  });
                  for (const path of paths)
                    expect(
                      existsSync(join(
                        root,
                        path
                      )),
                    ).toBe(true);
                },
              }),
              it({
                name: 'every lock directory holds a manifest and a lockfile, and every check binary is a binary of the crate',
                fn: async () => {
                  for (const directory of files.lockDirectories) {
                    expect(
                      existsSync(join(
                        root,
                        directory,
                        manifestFileName
                      )),
                    ).toBe(true);
                    expect(
                      existsSync(join(
                        root,
                        directory,
                        lockFileName
                      )),
                    ).toBe(true);
                  }
                  const lines = (await readRepositoryFile(manifestPath)).split('\n');
                  for (const bin of entry.checkBins)
                    expect(lines).toContain(`name = "${bin}"`);
                },
              }),
              it({
                name: 'a program has archives of its binaries on GitHub, and a library that has a release has its source package',
                fn: async () => {
                  const release = entry.publishSettings.githubRelease;
                  expect(entry.checkBins.length > 0).toBe((release?.builds.length ?? 0) > 0);
                  if ((entry.checkBins.length === 0) && (release !== undefined))
                    expect(release.sourcePackage).toBe(true);
                },
              }),
              it({
                name: 'a crate that ships release archives declares the binstall layout its tag and archive names use',
                fn: async () => {
                  if (entry.checkBins.length === 0)
                    return;
                  const lines = (await readRepositoryFile(manifestPath)).split('\n');
                  const values = tableValues({ lines, header: '[package.metadata.binstall]' });
                  expect(values.get('pkg-url')).toBe('{ repo }/releases/download/{ name }-v{ version }/{ name }-{ version }-{ target }{ archive-suffix }');
                  expect(values.get('bin-dir')).toBe('{ name }-{ version }-{ target }/{ bin }{ binary-ext }');
                  expect(values.get('pkg-fmt')).toBe('tgz');
                  if (entry.publishSettings.githubRelease?.builds.some(function buildsWindows({ target }) {
                    return target.includes('windows');
                  }) === true) {
                    for (const target of ['x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc']) {
                      const override = tableValues({
                        lines,
                        header: `[package.metadata.binstall.overrides.${target}]`,
                      });
                      expect(override.get('pkg-fmt')).toBe('zip');
                    }
                  }
                },
              }),
            ],
          });
        }),
    }),
    describe({
      name: 'the release workflow file',
      children: [
        it({
          name: 'declares the workflow name the await command checks for',
          fn: async () => {
            expect(releaseLines[0]).toBe(`name: ${releaseWorkflowName}`);
          },
        }),
        it({
          name: 'is started by hand only: workflow_dispatch and no other trigger',
          fn: async () => {
            const start = releaseLines.indexOf('on:');
            const end = releaseLines.indexOf('permissions: {}');
            expect(start).toBeGreaterThan(-1);
            expect(end).toBeGreaterThan(start);
            const triggers = releaseLines.slice(
              start,
              end
            )
              .join('\n');
            expect(triggers).toContain('workflow_dispatch:');
            for (const other of ['push:', 'pull_request', 'schedule:', 'workflow_call:', 'workflow_run:'])
              expect(triggers).not.toContain(other);
          },
        }),
        it({
          name: 'declares every input the dispatch command sends, the dry run switch included',
          fn: async () => {
            for (const name of Object.values(releaseWorkflowInputs))
              expect(releaseLines).toContain(`      ${name}:`);
          },
        }),
        it({
          name: 'gives the token no permission by default and write access to contents or to actions in one job each',
          fn: async () => {
            expect(releaseLines).toContain('permissions: {}');
            expect(countLines({ lines: releaseLines, text: 'contents: write' })).toBe(1);
            expect(countLines({ lines: releaseLines, text: 'actions: write' })).toBe(1);
          },
        }),
        it({
          name: 'lets releases of different crates run together, real and rehearsed, with the full queue and no cancellation',
          fn: async () => {
            const releaseBlock = concurrencyBlock({ lines: releaseLines });
            expect(releaseBlock.length).toBe(3);
            const releaseExpression = concurrencyValue({ block: releaseBlock, name: 'group' });
            expect(concurrencyValue({ block: releaseBlock, name: 'cancel-in-progress' })).toBe('false');
            expect(concurrencyValue({ block: releaseBlock, name: 'queue' })).toBe('max');
            const publishExpression = concurrencyValue({ block: concurrencyBlock({ lines: publishLines }), name: 'group' });

            const crates = registryCrateNames(registry);
            expect(crates.length).toBeGreaterThan(1);
            const realGroups = crates.map(function realGroup(crate) {
              return groupForCrate({ expression: releaseExpression, crate, dryRun: false });
            });
            const rehearsalGroups = crates.map(function rehearsal(crate) {
              return groupForCrate({ expression: releaseExpression, crate, dryRun: true });
            });
            const publishGroups = crates.map(function publishGroup(crate) {
              return groupForCrate({ expression: publishExpression, crate, dryRun: false });
            });
            const publishRehearsals = crates.map(function publishRehearsal(crate) {
              return groupForCrate({ expression: publishExpression, crate, dryRun: true });
            });

            // Each release has a branch of its own, so no release of one crate waits for another's; two of one crate
            // would move the same branch, so they share a group. The names stay apart from cargo-publish's groups.
            expect(new Set(realGroups).size).toBe(crates.length);
            expect(new Set(rehearsalGroups).size).toBe(crates.length);
            for (const group of realGroups)
              expect(rehearsalGroups).not.toContain(group);
            for (const group of [...publishGroups, ...publishRehearsals]) {
              expect(realGroups).not.toContain(group);
              expect(rehearsalGroups).not.toContain(group);
            }
          },
        }),
        it({
          name: 'pins every external action to a full commit hash',
          fn: async () => {
            const targets = releaseLines.map(function trimmed(line) {
              return line.trim();
            })
              .filter(function isUses(line) {
                return line.startsWith('uses: ');
              })
              .map(function target(line) {
                return line.slice('uses: '.length);
              });
            expect(targets.length).toBeGreaterThan(0);
            for (const target of targets) {
              const hash = target.slice(target.indexOf('@') + 1);
              expect(target.startsWith('./') || ((hash.length === maximumShaLength) && (target.includes('@')))).toBe(true);
            }
          },
        }),
        it({
          name: 'never writes an expression into a script, so no input can become shell syntax',
          fn: async () => {
            const scripts = runScripts(releaseLines);
            expect(scripts.length).toBeGreaterThan(3);
            for (const script of scripts)
              for (const line of script)
                expect(line).not.toContain('${{');
          },
        }),
        it({
          name: 'keeps every script within the workflow shell budget: two lines, no pipe, chain, semicolon or substitution',
          fn: async () => {
            for (const script of runScripts(releaseLines)) {
              expect(script.length).toBeLessThanOrEqual(2);
              for (const line of script)
                for (const banned of ['|', ' && ', ';', '$(', '`'])
                  expect(line).not.toContain(banned);
            }
          },
        }),
        it({
          name: 'installs the libraries the compositor crate links before the release command builds it, for that crate only',
          fn: async () => {
            const stepAt = releaseLines.indexOf('    - name: Install the system libraries the compositor crate links');
            const releaseAt = releaseLines.findIndex(function isRelease(line) {
              return line.includes('bin/release.ts');
            });
            expect(stepAt).toBeGreaterThan(-1);
            expect(stepAt).toBeLessThan(releaseAt);
            expect(releaseLines[stepAt + 1]).toBe(
              `      if: \${{ inputs.crate == 'monochromatic-nested-wayland-session' }}`,
            );
            // The publish workflow installs the entry's packages for the same crate, so a release that builds it needs
            // the same set.
            const libraries = registry.get('monochromatic-nested-wayland-session')?.publishSettings.systemPackages ?? [];
            expect(libraries.length).toBeGreaterThan(0);
            const installed = releaseLines.slice(stepAt, stepAt + 7).join('\n');
            for (const library of libraries)
              expect(installed).toContain(library);
          },
        }),
        it({
          name: 'runs the release command for the chosen crate on the runner host, with the note after a double hyphen',
          fn: async () => {
            expect(releaseLines.map(function trimmed(line) {
              return line.trim();
            })).toContain(
              `run: node package/crate-release/cli/bin/release.ts --crate "$CRATE" --host ${runnerHost} -- "$FROM" "$TO" "$NOTE"`,
            );
          },
        }),
        it({
          name: 'runs the release checks of the dispatched ref before it checks out the commit, so no old commit skips one',
          fn: async () => {
            const steps = jobBlocks(releaseLines)
              .filter(function isRelease(job) {
                return job.id === 'release';
              })
              .flatMap(function stepsOf(job) {
                return stepBlocks(job.lines);
              });
            const checkedAt = steps.findIndex(function prepares(step) {
              return step.some(function runsPrepare(line) {
                return line.includes('bin/prepare-release.ts');
              });
            });
            const namedAt = steps.findIndex(function checksOutTheCommit(step) {
              return step.some(function hasRef(line) {
                return line.trim()
                  .startsWith('ref:');
              });
            });
            const releasedAt = steps.findIndex(function releases(step) {
              return step.some(function runsRelease(line) {
                return line.includes('bin/release.ts');
              });
            });
            expect(checkedAt).toBeGreaterThan(-1);
            expect(namedAt).toBeGreaterThan(checkedAt);
            expect(releasedAt).toBeGreaterThan(namedAt);
          },
        }),
        it({
          name: 'writes to the default branch by no push of its own: the bump goes to the release branch the check made',
          fn: async () => {
            expect(releaseLines.join('\n')).toContain(
              'run: node package/crate-release/cli/bin/push-release.ts --repo "$GITHUB_REPOSITORY" --branch "$BRANCH" --scratch-dir "$RUNNER_TEMP" --commit-output "$GITHUB_OUTPUT"',
            );
            expect(releaseLines).toContain(`        BRANCH: \${{ steps.prepare.outputs.${releaseBranchOutput} }}`);
            for (const script of runScripts(releaseLines))
              for (const line of script)
                expect(line).not.toContain('git push');
          },
        }),
        it({
          name: 'hands the release branch and the bump commit from the release job to the publish job through its outputs',
          fn: async () => {
            const releaseAt = releaseLines.indexOf('  release:');
            const publishAt = releaseLines.indexOf('  publish:');
            expect(releaseAt).toBeGreaterThan(-1);
            expect(publishAt).toBeGreaterThan(releaseAt);
            for (const output of [releaseBranchOutput, releaseCommitOutput]) {
              expect(releaseLines.slice(releaseAt, publishAt).join('\n')).toContain(`      ${output}: \${{ steps.`);
              expect(releaseLines.slice(publishAt).join('\n')).toContain(`\${{ needs.release.outputs.${output} }}`);
            }
          },
        }),
        it({
          name: 'merges the bump only after every other job of the publish workflow has ended',
          fn: async () => {
            const jobs = jobBlocks(publishLines);
            const merge = jobs.find(function isMerge(job) {
              return job.id === 'merge-release';
            });
            /**
             The two checks beside a release, which merge-release deliberately does not wait for.
             */
            const longChecks = ['git-wrapper-release-check', 'git-wrapper-zfs-worktree-tests'];
            const ids = jobs.map(function idOf(job) {
              return job.id;
            });
            for (const check of longChecks)
              expect(ids).toContain(check);
            const needs = (merge?.lines.find(function isNeeds(line) {
              return line.trim()
                .startsWith('needs:');
            }) ?? '').trim()
              .slice('needs: ['.length, -1)
              .split(', ');
            expect(needs.toSorted()).toEqual(jobs
              .map(function idOf(job) {
                return job.id;
              })
              .filter(function isOther(id) {
                return (id !== 'merge-release') && (!longChecks.includes(id));
              })
              .toSorted());
          },
        }),
        it({
          name: 'names jobs of the publish workflow as the publish jobs and the required job the merge asks for',
          fn: async () => {
            const ids = jobBlocks(publishLines).map(function idOf(job) {
              return job.id;
            });
            for (const id of [...publishJobNames, requiredJobName])
              expect(ids).toContain(id);
            expect(ids.filter(function publishes(id) {
              return id.startsWith('publish-');
            })
              .toSorted()).toEqual(publishJobNames.toSorted());
          },
        }),
        it({
          name: 'gives each crate a publish group of its own, so one crate\'s two long checks hold no other crate\'s release',
          fn: async () => {
            /**
             The publish workflow's group expression.
             */
            const publishExpression = concurrencyValue({ block: concurrencyBlock({ lines: publishLines }), name: 'group' });
            /**
             Two different crates of the registry.
             */
            const crates = registryCrateNames(registry);
            const first = crates[0] ?? '';
            const second = crates.find(function isOther(crate) {
              return crate !== first;
            }) ?? '';
            expect(first).not.toBe('');
            expect(second).not.toBe('');
            const firstGroup = groupForCrate({ expression: publishExpression, crate: first, dryRun: false });
            const secondGroup = groupForCrate({ expression: publishExpression, crate: second, dryRun: false });
            expect(firstGroup).not.toBe(secondGroup);
            expect(groupForCrate({ expression: publishExpression, crate: first, dryRun: false })).toBe(firstGroup);
          },
        }),
        it({
          name: 'refuses build-and-test-only when the dispatch is not a dry run',
          fn: async () => {
            /**
             The step that refuses the combination.
             */
            const refusal = stepBlocks(releaseLines)
              .find(function refuses(step) {
                return step.some(function hasCondition(line) {
                  return line.trim() === `if: \${{ inputs.build-and-test-only && !inputs.dry-run }}`;
                });
              });
            expect(refusal).toBeDefined();
            /**
             The step's script lines.
             */
            const script = (refusal ?? [])
              .filter(function isCode(line) {
                return !line.trim()
                  .startsWith('#');
              })
              .join('\n');
            expect(script).toContain('exit 1');
            expect(script).toContain('build-and-test-only');
          },
        }),
        it({
          name: 'declares a build-and-test-only input and hands it from the publish job to the program that starts cargo-publish',
          fn: async () => {
            expect(releaseLines).toContain('      build-and-test-only:');
            /**
             The job that starts cargo-publish.
             */
            const publishJob = jobBlocks(releaseLines)
              .find(function isPublish(job) {
                return job.id === 'publish';
              });
            expect(publishJob).toBeDefined();
            expect((publishJob?.lines ?? []).join('\n')).toContain(`BUILD_AND_TEST_ONLY: \${{ inputs.build-and-test-only }}`);
          },
        }),
        it({
          name: 'starts cargo-publish through the program that cancels an older run whose deciding jobs passed and only checks remain',
          fn: async () => {
            const publishJob = jobBlocks(releaseLines)
              .find(function isPublish(job) {
                return job.id === 'publish';
              });
            expect(publishJob).toBeDefined();
            const text = (publishJob?.lines ?? [])
              .filter(function isCode(line) {
                return !line.trim()
                  .startsWith('#');
              })
              .join('\n');
            expect(text).toContain('node package/crate-release/cli/bin/start-cargo-publish.ts');
            expect(text).not.toContain('gh workflow run');
          },
        }),
        ...[
          {
            workflow: releaseWorkflow,
            lines: releaseLines,
          },
          {
            workflow: defaultWorkflow,
            lines: publishLines,
          },
        ].map(function workflowCase({
          workflow,
          lines,
        }) {
          return it({
            name: `${workflow} runs no file of the repository in a step before a checkout stands`,
            fn: async () => {
              expect(jobsRunningRepositoryFileBeforeCheckout({ lines })).toEqual([]);
            },
          });
        }),
        it({
          name: 'targets a dry-run input, a crate input and a release commit input that the publish workflow declares',
          fn: async () => {
            expect(publishLines).toContain(`      ${releaseWorkflowInputs.dryRun}:`);
            expect(publishLines).toContain(`      ${releaseWorkflowInputs.crate}:`);
            expect(publishLines).toContain(`      ${publishReleaseCommitInput}:`);
          },
        }),
      ],
    }),
    describe({
      name: 'the publish workflow release tags',
      children: [
        it({
          name: 'name the commit the run was dispatched on in the release job, because that is the commit its archives, crate and attestations come from',
          fn: async () => {
            /**
             The steps of the action both release jobs run, which creates the release.
             */
            const creating = stepBlocks((await readRepositoryFile('.github/actions/cargo-github-release-crate/action.yml'))
              .split('\n'))
              .filter(function createsRelease(step) {
                return step.some(function runsCreate(line) {
                  return line.trim()
                    .endsWith('crate-github-release-step.ts create');
                });
              });
            // The release program passes SHA as the release's target, which its own tests show.
            expect(creating).toHaveLength(1);
            expect((creating[0] ?? []).join('\n')).toContain(`SHA: \${{ github.sha }}`);
          },
        }),
        it({
          name: 'lets every checkout use the run commit, never a branch or the release commit input, so every job builds the tagged commit',
          fn: async () => {
            const checkouts = jobBlocks(publishLines)
              .flatMap(function checkoutsOf(job) {
                return stepBlocks(job.lines)
                  .filter(function checksOutRepository(step) {
                    return step.some(function usesCheckout(line) {
                      return line.trim()
                        .startsWith('uses: actions/checkout@');
                    });
                  })
                  .map(function pair(step) {
                    return { jobId: job.id, step };
                  });
              });
            expect(checkouts.length).toBeGreaterThan(0);
            const pinned = checkouts.filter(function pinsAnotherCommit(entry) {
              return entry.step.some(function hasRef(line) {
                return line.trim()
                  .startsWith('ref:');
              });
            })
              .map(function name(entry) {
                return entry.jobId;
              });
            expect(pinned).toEqual([]);
          },
        }),
        it({
          name: 'reads the release commit input only in the detect guard and the merge, never as a tag target or build ref',
          fn: async () => {
            const reading = jobBlocks(publishLines)
              .filter(function readsReleaseCommit(job) {
                return job.lines.some(function reads(line) {
                  return (!line.trim()
                    .startsWith('#')) && line.includes(`inputs.${publishReleaseCommitInput}`);
                });
              })
              .map(function idOf(job) {
                return job.id;
              });
            expect(reading.toSorted()).toEqual(['detect', 'merge-release']);
          },
        }),
        it({
          name: 'states in the package README which commit a tag names and why a reader follows it',
          fn: async () => {
            const readme = await readRepositoryFile('package/crate-release/cli/README.md');
            expect(readme).toContain("A crate release's tag names the commit the `cargo-publish.yml` run was dispatched on,");
            expect(readme).toContain('and following the tag reaches exactly the source they were built from.');
          },
        }),
      ],
    }),
  ],
});

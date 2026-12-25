/**
 The dependency group's own proof that the pnpm metadata mirror an offline lockfile regeneration reads is in step with the
 lock it writes, and what a night whose proof refuses leaves behind.

 The refusal text is not invented: `Error: ERR_PNPM_TARBALL_URL_MISMATCH` and the `N lockfile entries failed verification:`
 line are the `Display` of `VerifyError::TarballUrlMismatch`
 (`pnpm/crates/lockfile-verification/src/errors.rs:115-120`, tag `v12.26.0`, commit `efe9d4f9042f`), the reason line each
 entry carries is `missing_artifact_violation`'s string
 (`pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/artifact_binding.rs:36`), and the help block is
 `STRUCTURAL_HINT` (`pnpm/crates/lockfile-verification/src/errors.rs:22-26`). The code and the reason line were captured
 from a real `launcher exec -- pnpm install --lockfile-only --offline` in the fixture this round measured, whose log is kept
 beside the round's report.

 The state the page calls the incident's own is a `v12/metadata` file that a moved version is missing from while
 `v12/metadata-full` is current; the scripted night this file feeds the group stands in for the moment the proof reads
 exactly that.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  atStepStart,
  type CommandOutcome,
  dailyUpdateGroups,
  type DailyUpdateEffects,
  FILE_NOT_THERE,
  type FileText,
  runGroup,
  type UpdateCommand,
  type UpdateGroup,
} from '../dist/final/node/testing.mjs';

//region The plan the group builds

/**
 Absolute path of the pretend machine-global lock, which the dependency group never reads.
 */
const GLOBAL_LOCK = '/config/chromapm.lock.json';

/**
 The dependency group of the plan `main` builds.

 @returns the group named `dependency locks`

 @example
 ```ts
 const group = dependencyGroup();
 ```
 */
function dependencyGroup(): UpdateGroup {
  /**
   The group whose steps run pnpm.
   */
  const found = dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },)
    .find(function named(group,) {
      return group.name === 'dependency locks';
    },);
  if (found === undefined) throw new Error('the plan has no dependency locks group',);
  return found;
}

/**
 One command of the group, with the step that runs it.

 @param command - the command

 @param step - its step

 @returns the pair
 */
function withStep({
  command,
  step,
}: {
  readonly command: UpdateCommand;
  readonly step: UpdateGroup['steps'][number];
},): { readonly command: UpdateCommand; readonly step: UpdateGroup['steps'][number]; } {
  return { command, step, };
}

/**
 The instant the step of the two regenerations starts in the questions about its commands.
 */
const STEP_START = new Date('2026-12-25T07:08:47.000Z',);

/**
 Every command of the group in the order the group runs them, each with its step, as a step that starts at
 {@link STEP_START} runs it.

 @returns the commands

 @example
 ```ts
 const commands = groupCommands();
 ```
 */
function groupCommands(): readonly { command: UpdateCommand; step: UpdateGroup['steps'][number]; }[] {
  return dependencyGroup().steps.flatMap(function ofStep(step,) {
    return step.commands.map(function ofCommand(command,) {
      return withStep({ command: atStepStart({ command, stepStart: STEP_START, },), step, },);
    },);
  },);
}

/**
 Whether a command is the pnpm lockfile regeneration the merge owner runs, in either its online or its offline form.

 @param command - the command

 @returns true for `launcher exec -- pnpm install --lockfile-only ...`
 */
/** The words every lockfile regeneration's label starts with, which `launcherExec` builds. */
const REGENERATION_PREFIX = 'launcher exec -- pnpm install --lockfile-only';

function isLockfileRegeneration(command: UpdateCommand,): boolean {
  return command.label.startsWith(REGENERATION_PREFIX,);
}

/**
 Whether a command is the offline form: the regeneration a merge owner runs, which reads the mirror and never fetches.

 @param command - the command

 @returns true for the regeneration with `--offline`
 */
function isOfflineRegeneration(command: UpdateCommand,): boolean {
  if (!isLockfileRegeneration(command,)) return false;
  return command.argv.includes('--offline',);
}

/**
 Whether a command is the online form: the regeneration that fetches what the mirror lacks.

 @param command - the command

 @returns true for the regeneration without `--offline`
 */
function isOnlineRegeneration(command: UpdateCommand,): boolean {
  if (!isLockfileRegeneration(command,)) return false;
  return !command.argv.includes('--offline',);
}

/**
 The one value of a `--config.<name>=<value>` argument, or the empty string when the command carries none of it.

 @param command - the command

 @param name - the setting's name

 @returns the value

 @example
 ```ts
 configValue({ command, name: 'referenceTime' }); // '2026-12-06T17:20:39.000Z'
 ```
 */
function configValue({
  command,
  name,
}: {
  readonly command: UpdateCommand;
  readonly name: string;
},): string {
  /**
   The argument that sets the setting.
   */
  const argument = command.argv.find(function setsSetting(word,) {
    return word.startsWith(`--config.${name}=`,);
  },);
  return argument === undefined ? '' : argument.slice(`--config.${name}=`.length,);
}

//endregion The plan the group builds

//region A night whose proof refuses

/**
 Absolute path of the pretend repository.
 */
const REPOSITORY = '/repo';

/**
 The lock as the night's update left it: each entry records the tarball URL the registry publishes, which
 `lockfileIncludeTarballUrl: true` records (`pnpm-workspace.yaml:236`).
 */
const LOCK_AFTER_UPDATE: string = `lockfileVersion: '9.0'

importers:
  packages/fixture:
    dependencies:
      valibot:
        specifier: '>=1.5.0'
        version: 1.6.0

packages:
  valibot@1.6.0:
    resolution: {integrity: sha512-r8Cpu38zehdfONp8KbtWDDAFR3S3sklmSm0hAn61yC5WUKJvMr4LTds+c3kQqkjw4bKliHlo29doqZk0mbiTXQ==, tarball: https://registry.npmjs.org/valibot/-/valibot-1.6.0.tgz}
`;

/**
 The catalog file the update writes, before the night's raise.
 */
const WORKSPACE_BEFORE = 'catalog:\n  valibot: \'>=1.5.0\'\n';

/**
 The catalog file the night's `catalog:tighten` raises.
 */
const WORKSPACE_AFTER = 'catalog:\n  valibot: \'>=1.6.0\'\n';

/**
 The files the repository tracks that the group may change.
 */
const TRACKED: readonly string[] = [
  'pnpm-lock.yaml',
  'pnpm-workspace.yaml',
  'rust-catalog.toml',
  'Cargo.lock',
  'Cargo.toml',
];

/**
 The refusal the fixture's own offline regeneration printed, one line per part of the producer's `Display`.
 */
const RECORDED_REFUSAL: string = `✗ Lockfile failed supply-chain policy check (3/3 entries in 5ms)
Error: ERR_PNPM_TARBALL_URL_MISMATCH

  × installing dependencies
  ╰─▶ 1 lockfile entries failed verification:
        valibot@1.6.0 could not be verified against the registry's published metadata
  help: The lockfile contains entries that pnpm cannot verify, whatever the configured policies. This can mean the lockfile is stale, or that it was tampered with — inspect recent changes to pnpm-lock.yaml before trusting it. If the changes look expected, run "pnpm clean --lockfile" and then "pnpm install" to rebuild from a fresh resolution.`;

/**
 One scripted night's world: the files, the commands that ran, and the commits made.
 */
type World = {
  /**
   File texts by absolute path; a path that is absent is a file that is not there.
   */
  readonly files: Map<string, FileText>;
  /**
   Labels of the commands that ran, in order.
   */
  readonly ran: string[];
  /**
   Commits made, in order.
   */
  readonly commits: { readonly message: string; readonly paths: readonly string[]; }[];
};

/**
 An outcome for a command that went through.

 @returns the outcome

 @example
 ```ts
 const outcome = passed();
 ```
 */
function passed(): CommandOutcome {
  return {
    exitCode: 0,
    timedOut: false,
    outputTail: '',
    outputScan: '',
    outputScanStandardOutput: '',
  };
}

/**
 The effects a scripted night runs against: files in memory, the group's own commands answered by their label, and the
 proof refusing with the captured text.

 @param world - the files, the commands and the commits

 @returns the effects

 @example
 ```ts
 const effects = scriptedEffects({ world });
 ```
 */
function scriptedEffects({ world, }: { readonly world: World; },): DailyUpdateEffects {
  return {
    runCommand: async function answer(command,) {
      world.ran.push(command.label,);
      if (command.argv.includes('deps:update',)) {
        world.files.set(`${REPOSITORY}/pnpm-lock.yaml`, LOCK_AFTER_UPDATE,);
        world.files.set(`${REPOSITORY}/pnpm-workspace.yaml`, WORKSPACE_BEFORE,);
        return passed();
      }
      if (command.argv.includes('catalog:tighten',)) {
        world.files.set(`${REPOSITORY}/pnpm-workspace.yaml`, WORKSPACE_AFTER,);
        return passed();
      }
      // The proof this round adds is the only command that reads the mirror offline, and on the night this test stands in
      // for, the metadata file a moved version is missing from is behind the lock: the captured refusal is its answer.
      // The whole block fits the 1,500 characters a command's tail keeps (`OUTPUT_TAIL_CHARACTERS`), which is where the
      // owner's sentence about it is read from.
      if (command.argv.includes('--offline',)) {
        return {
          exitCode: 1,
          timedOut: false,
          outputTail: RECORDED_REFUSAL,
          outputScan: RECORDED_REFUSAL,
          outputScanStandardOutput: '',
        };
      }
      return passed();
    },
    dirtyPaths: () => Promise.resolve([],),
    trackedPaths: () => Promise.resolve([...TRACKED,],),
    readText: (absolutePath,) => Promise.resolve(world.files.get(absolutePath,) ?? FILE_NOT_THERE,),
    writeText: ({ absolutePath, text, },) => {
      world.files.set(absolutePath, text,);
      return Promise.resolve();
    },
    removeFile: (absolutePath,) => {
      world.files.delete(absolutePath,);
      return Promise.resolve();
    },
    commit: ({ message, paths, },) => {
      world.commits.push({ message, paths, },);
      return Promise.resolve();
    },
    headCommit: () => Promise.resolve('before-the-night',),
    notify: () => Promise.resolve(),
    log: () => undefined,
    repository: REPOSITORY,
  };
}

//endregion A night whose proof refuses

await describe({
  name: '',
  children: [
    describe({
      name: 'the dependency group\'s own proof of the offline mirror',
      concurrency: 1,
      children: [
        it({
          name: 'runs the offline lockfile regeneration a merge owner runs, as its own last word',
          fn: async () => {
            /**
             Every command of the group, in order.
             */
            const commands = groupCommands();
            /**
             The offline regeneration's place, or -1 when the group runs none.
             */
            const offline = commands.findIndex(function isProof(entry,) {
              return isOfflineRegeneration(entry.command,);
            },);
            expect(offline,).toBeGreaterThan(-1,);
            // Nothing after it: the proof is the group's last word, so a mirror that is behind for the lock the group is
            // about to land is a refusal of the group, not a warning it walks past.
            expect(offline,).toBe(commands.length - 1,);
            expect(commands[offline]?.command.argv.includes('--lockfile-only',),).toBe(true,);
          },
        },),
        it({
          name: 'fills the two mirror namespaces the offline read uses with an online regeneration, before the proof',
          fn: async () => {
            /**
             Every command of the group, in order.
             */
            const commands = groupCommands();
            /**
             The online regeneration's place, or -1 when the group runs none.
             */
            const online = commands.findIndex(function isWriter(entry,) {
              return isOnlineRegeneration(entry.command,);
            },);
            expect(online,).toBeGreaterThan(-1,);
            /**
             The proof's place, or -1 when the group runs none.
             */
            const offline = commands.findIndex(function isProof(entry,) {
              return isOfflineRegeneration(entry.command,);
            },);
            expect(offline,).toBeGreaterThan(online,);
            // Both are forced past pnpm's repeat-install shortcut: an install that finds nothing changed returns before it
            // reads the verifier or its cache, and then neither command would touch the mirror at all
            // (`pnpm/crates/package-manager/src/install/run/fast_path.rs:69-74`, tag `v12.26.0`).
            for (const entry of [commands[online], commands[offline],]) {
              expect(configValue({ command: entry?.command as UpdateCommand, name: 'optimisticRepeatInstall', },),)
                .toBe('false',);
            }
          },
        },),
        it({
          name: 'gives the proof a reference time no record of the writer\'s can answer for',
          fn: async () => {
            /**
             Every command of the group, in order.
             */
            const commands = groupCommands();
            /**
             The online regeneration.
             */
            const online = commands.find(function isWriter(entry,) {
              return isOnlineRegeneration(entry.command,);
            },);
            /**
             The proof.
             */
            const offline = commands.find(function isProof(entry,) {
              return isOfflineRegeneration(entry.command,);
            },);
            expect(online,).toBeDefined();
            expect(offline,).toBeDefined();
            /**
             The instant the writer evaluates time-dependent policy as of.
             */
            const writerTime = configValue({ command: online?.command as UpdateCommand, name: 'referenceTime', },);
            /**
             The instant the proof evaluates it as of.
             */
            const proofTime = configValue({ command: offline?.command as UpdateCommand, name: 'referenceTime', },);
            expect(writerTime,).not.toBe('',);
            expect(proofTime,).not.toBe('',);
            // A verdict recorded at an instant later than the reader's does not answer for it, and one recorded at the
            // same or an earlier instant does (`past_check_time_is_not_later`,
            // `pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/policy_snapshot.rs:140-171`, tag
            // `v12.26.0`). The writer runs first and its record must not answer for the proof, so its instant is the later
            // one.
            expect(Date.parse(proofTime,),).toBeLessThan(Date.parse(writerTime,),);
          },
        },),
        it({
          name: 'holds no instant in the plan, which is built before anything is resolved',
          fn: async () => {
            // On 2026-12-25 the plan was built at 06:36:50Z and the update resolved half an hour later. It took a version
            // that had turned a day old in between, and the proof refused it as of the plan's instant.
            for (const step of dependencyGroup().steps) {
              for (const command of step.commands) {
                expect(configValue({ command, name: 'referenceTime', },),).toBe('',);
              }
            }
          },
        },),
        it({
          name: 'judges the lock as of the start of its own step, after the last command that resolves',
          fn: async () => {
            /**
             The night's files and what it did.
             */
            const world: World = {
              files: new Map<string, FileText>([
                [`${REPOSITORY}/pnpm-lock.yaml`, 'lock-before-the-night',],
                [`${REPOSITORY}/pnpm-workspace.yaml`, WORKSPACE_BEFORE,],
              ],),
              ran: [],
              commits: [],
            };
            /**
             The scripted night.
             */
            const effects = scriptedEffects({ world, },);
            /**
             When each command before the regenerations had answered, in order.
             */
            const answeredAt: number[] = [];
            /**
             The regenerations as they ran.
             */
            const regenerations: UpdateCommand[] = [];
            await runGroup({
              effects: {
                ...effects,
                runCommand: async function timed(command,) {
                  /**
                   What the scripted night answers.
                   */
                  const outcome = await effects.runCommand(command,);
                  if (isLockfileRegeneration(command,))
                    regenerations.push(command,);
                  else if (regenerations.length === 0)
                    answeredAt.push(Date.now(),);
                  return outcome;
                },
              },
              group: dependencyGroup(),
            },);
            expect(regenerations,).toHaveLength(2,);
            /**
             The instants the writer and its proof were given.
             */
            const [writer, proof,] = regenerations.map(function instantOf(command,) {
              return Date.parse(configValue({ command, name: 'referenceTime', },),);
            },);
            expect(writer,).toBeGreaterThanOrEqual(answeredAt.at(-1,) ?? Number.NaN,);
            expect(writer,).toBeLessThanOrEqual(Date.now(),);
            expect(proof,).toBeLessThan(writer ?? Number.NaN,);
          },
        },),
        it({
          name: 'keeps both commands in a hard step, so a refused proof puts the group\'s files back',
          fn: async () => {
            /**
             Every command of the group, in order.
             */
            const commands = groupCommands();
            /**
             The two regenerations: the online writer and its offline proof.
             */
            const regenerations = commands.filter(function regenerates(entry,) {
              return isLockfileRegeneration(entry.command,);
            },);
            expect(regenerations,).toHaveLength(2,);
            for (const entry of regenerations) {
              expect(entry.step.soft,).toBe(false,);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'a night whose proof refuses',
      children: [
        it({
          name: 'lands nothing and names the refusal the offline read printed',
          fn: async () => {
            /**
             The night's files and what it did.
             */
            const world: World = {
              files: new Map<string, FileText>([
                [`${REPOSITORY}/pnpm-lock.yaml`, 'lock-before-the-night',],
                [`${REPOSITORY}/pnpm-workspace.yaml`, WORKSPACE_BEFORE,],
                [`${REPOSITORY}/rust-catalog.toml`, 'catalog-before-the-night',],
                [`${REPOSITORY}/Cargo.lock`, 'cargo-lock-before-the-night',],
                [`${REPOSITORY}/Cargo.toml`, 'manifest-before-the-night',],
              ],),
              ran: [],
              commits: [],
            };
            /**
             What the group did.
             */
            const report = await runGroup({
              effects: scriptedEffects({ world, },),
              group: dependencyGroup(),
            },);
            expect(report.outcome,).toBe('failed',);
            expect(report.committed,).toStrictEqual([],);
            expect(world.commits,).toStrictEqual([],);
            /**
             The whole report, for reading the refusal's two parts out of it.
             */
            const problems = report.problems.join('\n',);
            expect(problems,).toContain('ERR_PNPM_TARBALL_URL_MISMATCH',);
            expect(problems,).toContain('valibot@1.6.0 could not be verified',);
            // The lock the night's own update wrote is put back, so a merge owner reads the tree as it was.
            expect(world.files.get(`${REPOSITORY}/pnpm-lock.yaml`,),).toBe('lock-before-the-night',);
            expect(world.files.get(`${REPOSITORY}/pnpm-workspace.yaml`,),).toBe(WORKSPACE_BEFORE,);
            // And the proof really ran: a night whose plan has no proof lands, and the assertion on the outcome fails
            // first, because that night reports `landed`.
            expect(
              world.ran.filter(function readsOffline(label,) {
                return label.includes('--offline',);
              },),
            ).toHaveLength(1,);
          },
        },),
      ],
    },),
  ],
},);

/**
 The daily update's dependency group on a night one family of packages cannot move: what lands, what is said about the
 family it held back, and what a night without that conflict leaves behind.

 Every effect is a scripted stand-in over files in memory, so no test touches the network, git, pnpm or the desktop. It
 answers the way pnpm 12 answers: a resolution that crosses the family fails after linking, the installed version decides
 what `catalog:tighten` raises, and a plain install keeps the version the lock holds while it re-records what the
 declarations say.

 The conflict text is quoted from a real capture of this repository's nightly run (see {@link RECORDED_CONFLICT}).

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  dailyUpdateGroups,
  type DailyUpdateEffects,
  FILE_NOT_THERE,
  runDailyUpdate,
  type UpdateCommand,
} from '../dist/final/node/testing.mjs';
import { RECORDED_CONFLICT, } from './daily-update-peer-hold-fixture.ts';


//region The repository the night ran in

/**
 Absolute path of the pretend repository.
 */
const REPOSITORY = '/repo';

/**
 Absolute path of the pretend machine-global lock.
 */
const GLOBAL_LOCK = '/config/chromapm.lock.json';

/**
 Absolute path of the pretend machine-global plan, beside its lock.
 */
const GLOBAL_PLAN = '/config/chromapm.plan.jsonc';

/**
 The catalog as `pnpm-workspace.yaml` declared it on 2026-11-30: the entries the conflict turns on, then the two floors the
 night's `catalog:tighten` raised.

 Quoted from the repository's own `pnpm-workspace.yaml` (the `@deck.gl/*` rows, the `@luma.gl/engine` row, and the
 `jsonc-eslint-parser` and `sharp` rows the 2026-11-30 journal's `TIGHT` lines name), with the catalog's other entries left
 out of this disposable copy.
 */
const WORKSPACE: string = `catalog:
  '@deck.gl/core': '>=9.4.2'
  '@deck.gl/layers': '>=9.4.2'
  '@deck.gl/mesh-layers': '>=9.4.2'
  '@luma.gl/engine': '>=9.4.2'
  jsonc-eslint-parser: '>=3.3.1'
  sharp: '>=0.35.5'
autoInstallPeers: false
strictPeerDependencies: true
`;

/**
 The catalog value the workspace declares for the family, pinned to the version the lock holds.
 */
const PINNED_ROW = '\'@luma.gl/engine\': \'9.4.2\'';

/**
 The catalog value the workspace declares for the family once `catalog:tighten` has raised it to what the last
 resolution installed.
 */
const RAISED_ROW = '\'@luma.gl/engine\': \'>=10.0.0\'';

/**
 The family's row of the lock as the retried command writes it: the declaration the retry ran under, pinned, beside the
 version the hold kept.
 */
const PINNED_LOCK_ROW: string = `'@luma.gl/engine':
      specifier: '9.4.2'
      version: 9.4.2`;

/**
 The family's row of the lock the tail's plain install re-records: the declaration the commit's workspace carries, beside
 the version the hold kept.
 */
const RECORDED_LOCK_ROW: string = `specifier: '>=9.4.2'
      version: 9.4.2`;

/**
 The lock as `pnpm-lock.yaml` recorded it before the night: the catalog's resolved versions, in pnpm 12's own shape.

 Quoted from the repository's own `pnpm-lock.yaml` (`catalogs.default`, the rows the conflict turns on), with the catalog's
 other entries left out.
 */
const LOCK: string = `lockfileVersion: '9.0'

catalogs:
  default:
    '@deck.gl/core':
      specifier: '>=9.4.2'
      version: 9.4.2
    '@luma.gl/engine':
      specifier: '>=9.4.2'
      version: 9.4.2
    jsonc-eslint-parser:
      specifier: '>=3.3.1'
      version: 3.3.1
    sharp:
      specifier: '>=0.35.5'
      version: 0.35.5
`;

/**
 Tracked files of the night's repository.
 */
const TRACKED: Readonly<Record<string, string>> = {
  'chromapm.lock.json': 'lock-before',
  'chromapm.plan.jsonc': 'plan',
  'pnpm-lock.yaml': LOCK,
  'pnpm-workspace.yaml': WORKSPACE,
  'rust-catalog.toml': 'catalog-before',
  'package/a/Cargo.lock': 'cargo-lock-before',
  'package/a/Cargo.toml': 'manifest-before',
};

/**
 The file a run keeps what it held back in, as the update names it.
 */
const HOLD_RECORD = `${REPOSITORY}/.cache/chromapm-daily-update-holds.json`;

/**
 The retired hold file name, assembled here so the live repository holds no such line.
 */
const RETIRED_HOLD_FILE = `${['toolchain', 'daily-update',].join('-',)}-holds.json`;

/**
 The label of the group's first tail command, which runs after the steps that update the locks and so starts on the files
 those steps left.
 */
const TAIL_FIRST_COMMAND_LABEL = 'pants --no-pantsd run //:catalog.tighten';

//endregion The repository the night ran in

//region A scripted night

/**
 What one scripted run recorded and what its files hold.
 */
type World = {
  /**
   Labels of the commands that ran, in order, one entry per run.
   */
  readonly ran: string[];
  /**
   File texts by absolute path; a path that is absent is a file that is not there.
   */
  readonly files: Map<string, string>;
  /**
   Commits made.
   */
  readonly commits: { readonly message: string; readonly paths: readonly string[]; }[];
  /**
   Notifications sent.
   */
  readonly notifications: { readonly title: string; readonly body: string; }[];
  /**
   Lines written to the pretend journal.
   */
  readonly logLines: string[];
  /**
   The version of the family's package the last resolution installed into `node_modules`, which a failed resolution also
   leaves behind, as the 2026-11-30 journal's `TIGHT` line shows.
   */
  installed: string;
  /**
   The lock text the group's tail read when its first command started, empty when no tail command ran; it says whether
   the held step's own writes were left for the tail or put back.
   */
  lockSeenByTheTail: string;
};

/**
 The text between the quotes that follow a key on the same line.

 @param text - the text to read

 @param key - the key as written, quotes included, such as `'@luma.gl/engine': '`

 @returns the value, or the empty string when the key is not there

 @example
 ```ts
 valueAfter({ text: "  'a': '1.0.0'", key: "  'a': '", }); // '1.0.0'
 ```
 */
function valueAfter({
  text,
  key,
}: {
  readonly text: string;
  readonly key: string;
},): string {
  /**
   Position just past the key.
   */
  const at = text.indexOf(key,);
  if (at === (-1))
    return '';
  /**
   Position of the quote that closes the value.
   */
  const end = text.indexOf(`'`, at + key.length,);
  return (end === (-1)) ? '' : text.slice(
    at + key.length,
    end,
  );
}

/**
 The version the lock records beside the family's `specifier:` line.

 @param lockText - the lock text

 @returns the version, or the empty string when the lock records none

 @example
 ```ts
 lockVersionOf(lockText); // '9.4.2'
 ```
 */
function lockVersionOf(lockText: string,): string {
  /**
   Position of the family's row.
   */
  const row = lockText.indexOf(`'@luma.gl/engine':\n      specifier: `,);
  if (row === (-1))
    return '';
  /**
   Position of the `version:` line inside the row.
   */
  const version = lockText.indexOf('      version: ', row,);
  if (version === (-1))
    return '';
  /**
   Where the value ends.
   */
  const end = lockText.indexOf('\n', version,);
  return lockText.slice(
    version + '      version: '.length,
    (end === (-1)) ? lockText.length : end,
  );
}

/**
 Whether a version satisfies the catalog value the workspace declares: an exact value, or a `>=` floor.

 @param range - catalog value as written

 @param version - version to test

 @returns true when the version may be resolved from that value
 */
function satisfies({ range, version, }: { readonly range: string; readonly version: string; },): boolean {
  if (!range.startsWith('>=',))
    return range === version;
  /**
   The declared floor, split into numbers.
   */
  const floor = range.slice(2,)
    .split('.',)
    .map(Number,);
  /**
   The candidate, split the same way.
   */
  const candidate = version.split('.',)
    .map(Number,);
  for (let index = 0; index < 3; index += 1) {
    /**
     The floor's part at this position, read as zero when the floor names fewer parts.
     */
    const floorPart = floor[index] ?? 0;
    /**
     The candidate's part at this position.
     */
    const candidatePart = candidate[index] ?? 0;
    if (candidatePart !== floorPart)
      return candidatePart > floorPart;
  }
  return true;
}

/**
 Builds the scripted world of one night.

 @param options - texts a file starts with beyond {@link TRACKED}, whether a resolution refuses the family even when it is
   put back to the version the lock held, and whether the conflict names a package the lock records no version for

 @returns the effects and the world they act on
 */
function scriptedNight({
  extraFiles = {},
  refusesEvenHeld = false,
  unattributable = false,
  familyCanMove = false,
}: {
  readonly extraFiles?: Readonly<Record<string, string>>;
  readonly refusesEvenHeld?: boolean;
  readonly unattributable?: boolean;
  readonly familyCanMove?: boolean;
},): { readonly effects: DailyUpdateEffects; readonly world: World; } {
  const world: World = {
    ran: [],
    files: new Map(Object.entries({
      ...TRACKED,
      ...extraFiles,
    },).map(([path, text,],) => [`${REPOSITORY}/${path}`, text,]),),
    commits: [],
    notifications: [],
    logLines: [],
    installed: '9.4.2',
    lockSeenByTheTail: '',
  };
  world.files.set(GLOBAL_LOCK, 'global-before',);
  world.files.set(GLOBAL_PLAN, 'global-plan',);
  /**
   One file of the world as it stands now, or the empty string when nothing is at that path.
   */
  const textOf = (path: string,): string => world.files.get(`${REPOSITORY}/${path}`,) ?? '';
  /**
   The catalog value the workspace declares for the family right now.
   */
  const declaredRange = (): string => valueAfter({
    text: textOf('pnpm-workspace.yaml',),
    key: `'@luma.gl/engine': '`,
  },);
  /**
   The version the lock records for the family, in `catalogs.default`.
   */
  const lockedVersion = (): string => lockVersionOf(textOf('pnpm-lock.yaml',),);
  /**
   Rewrites the family's rows of the lock to a resolved version and the declared catalog value.
   */
  const writeLock = ({ version, specifier, }: { readonly version: string; readonly specifier: string; },): void => {
    world.files.set(
      `${REPOSITORY}/pnpm-lock.yaml`,
      textOf('pnpm-lock.yaml',)
        .replace(
        `'@luma.gl/engine':\n      specifier: '${valueAfter({
            text: textOf('pnpm-lock.yaml',),
            key: `'@luma.gl/engine':\n      specifier: '`,
          },)}'\n      version: ${lockVersionOf(textOf('pnpm-lock.yaml',),)}\n`,
        `'@luma.gl/engine':\n      specifier: '${specifier}'\n      version: ${version}\n`,
        )
        // The two floors the night moved beside the family, which is what makes the lock differ from the one the group
        // found.
        .replace('version: 3.3.1', 'version: 3.3.2',)
        .replace('version: 0.35.5', 'version: 0.35.6',),
    );
  };
  /**
   The output of a resolution that crossed the family: the recorded block, or one naming a package the lock has no row
   for.
   */
  const conflict = (unattributable
    ? RECORDED_CONFLICT.replaceAll('@luma.gl/engine', '@luma.gl/shadertoolkit',)
    : RECORDED_CONFLICT);
  /**
   Resolves the family the way pnpm does: the highest version the declarations allow, and a refusal when that version
   cannot satisfy the peers the tree already asks for.
   */
  const resolve = ({ keepLocked, }: { readonly keepLocked: boolean; },): { exitCode: number; output: string; } => {
    /**
     The version the declarations allow, which the lock's version wins when it still satisfies them.
     */
    const version = (keepLocked && satisfies({
      range: declaredRange(),
      version: lockedVersion(),
    }))
      ? lockedVersion()
      : (declaredRange() === '9.4.2' ? '9.4.2' : '10.0.0');
    world.installed = version;
    writeLock({
      version,
      specifier: declaredRange(),
    },);
    /**
     Whether this resolution is the one the peers refuse: the one that crosses the family, or any resolution at all on a
     night the family cannot be put back.
     */
    const refused = ((version === '10.0.0') && (!familyCanMove))
      || (refusesEvenHeld && (declaredRange() === '9.4.2'));
    return refused
      ? {
        exitCode: 1,
        output: `Progress: resolved 50, reused 636, downloaded 39, added 50, done\n${conflict}`,
      }
      : {
        exitCode: 0,
        output: '',
      };
  };
  const effects: DailyUpdateEffects = {
    repository: REPOSITORY,
    runCommand: (command: UpdateCommand,) => {
      world.ran.push(command.label,);
      // What the group's tail found when its first command started, which is the lock the step before it left behind.
      if (command.label === TAIL_FIRST_COMMAND_LABEL)
        world.lockSeenByTheTail = textOf('pnpm-lock.yaml',);
      if (command.label === 'pants --no-pantsd run //:chromapm.update') {
        world.files.set(`${REPOSITORY}/chromapm.lock.json`, 'lock-after',);
        return Promise.resolve({
          exitCode: 0,
          timedOut: false,
          outputScan: '',
          outputScanStandardOutput: '',
          outputTail: '',
        },);
      }
      else if (command.label === 'pants --no-pantsd export-codegen //:deps.update') {
          /**
           The resolution the update asks pnpm for: the newest the declarations allow, never the lock's version.
           */
        const resolution = resolve({ keepLocked: false, },);
        return Promise.resolve({
          exitCode: resolution.exitCode,
          timedOut: false,
          outputScan: resolution.output,
          outputScanStandardOutput: '',
          outputTail: resolution.output,
        },);
      }
      else if (command.label === 'launcher exec -- cargo-shadow update') {
        world.files.set(`${REPOSITORY}/package/a/Cargo.lock`, 'cargo-lock-after',);
        return Promise.resolve({
          exitCode: 0,
          timedOut: false,
          outputScan: '',
          outputScanStandardOutput: '',
          outputTail: '',
        },);
      }
      else if (command.label === TAIL_FIRST_COMMAND_LABEL) {
          // Every floor rises to what the last resolution installed, which is what raises the family's own row once a
          // failed resolution has already linked a version the peers refuse.
        world.files.set(
          `${REPOSITORY}/pnpm-workspace.yaml`,
          textOf('pnpm-workspace.yaml',)
            .replace('\'@luma.gl/engine\': \'>=9.4.2\'', world.installed === '10.0.0' ? RAISED_ROW : '\'@luma.gl/engine\': \'>=9.4.2\'',)
            .replace('jsonc-eslint-parser: \'>=3.3.1\'', 'jsonc-eslint-parser: \'>=3.3.2\'',)
            .replace('sharp: \'>=0.35.5\'', 'sharp: \'>=0.35.6\'',),
        );
        return Promise.resolve({
          exitCode: 0,
          timedOut: false,
          outputScan: '',
          outputScanStandardOutput: '',
          outputTail: '',
        },);
      }
      else if (command.label === 'launcher exec -- pnpm install') {
          /**
           The plain install: the lock's version stays when it satisfies the declarations, and the declarations are
           re-recorded next to it.
           */
        const resolution = resolve({ keepLocked: true, },);
        return Promise.resolve({
          exitCode: resolution.exitCode,
          timedOut: false,
          outputScan: resolution.output,
          outputScanStandardOutput: '',
          outputTail: resolution.output,
        },);
      }
      else if (command.label === 'launcher exec -- pnpm install --frozen-lockfile') {
          /**
           The catalog value the lock records.
           */
        const recorded = valueAfter({
          text: textOf('pnpm-lock.yaml',),
          key: `'@luma.gl/engine':\n      specifier: '`,
        },);
        return declaredRange() === recorded
          ? Promise.resolve({
            exitCode: 0,
            timedOut: false,
            outputScan: '',
            outputScanStandardOutput: '',
            outputTail: '',
          },)
          : Promise.resolve({
            exitCode: 1,
            timedOut: false,
            outputScan: `ERR_PNPM_LOCKFILE_CONFIG_MISMATCH: the workspace has ${declaredRange()} and the lock has ${recorded}`,
            outputScanStandardOutput: '',
            outputTail: 'ERR_PNPM_LOCKFILE_CONFIG_MISMATCH',
          },);
      }
      return Promise.resolve({
        exitCode: 0,
        timedOut: false,
        outputScan: '',
        outputScanStandardOutput: '',
        outputTail: '',
      },);
      
    },
    dirtyPaths: () => Promise.resolve([],),
    trackedPaths: () => Promise.resolve(Object.keys(TRACKED,),),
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
      world.commits.push({
        message,
        paths,
      },);
      return Promise.resolve();
    },
    headCommit: () => Promise.resolve(`commit-${world.commits.length}`,),
    notify: (request,) => {
      world.notifications.push(request,);
      return Promise.resolve();
    },
    log: (line,) => {
      world.logLines.push(line,);
    },
  };
  return {
    effects,
    world,
  };
}

/**
 Everything the owner was told of a run: its one notification and its journal lines.

 @param world - what the run left

 @returns the texts joined
 */
function toldOf(world: World,): string {
  return [
    ...world.notifications.map(function body(request,) {
      return request.body;
    },),
    ...world.logLines,
    ...world.commits.map(function message(commit,) {
      return commit.message;
    },),
  ].join('\n',);
}

/**
 The hold's own sentence, as the run wrote it into the journal.

 @param world - what the run left

 @returns the sentence, or the empty string when the run said no hold

 @example
 ```ts
 holdSentenceOf(world); // 'dependency locks: `pants --no-pantsd export-codegen //:deps.update` met a version conflict, ...'
 ```
 */
function holdSentenceOf(world: World,): string {
  return world.logLines.find(function namesTheHold(line,) {
    return line.includes('met a version conflict',);
  },) ?? '';
}

/**
 How often a text holds another.

 @param text - the text to read

 @param part - the part to count

 @returns the number of times it stands in the text, zero for an empty part
 */
function timesSaid({ text, part, }: { readonly text: string; readonly part: string; },): number {
  return (part === '') ? 0 : text.split(part,).length - 1;
}

//endregion A scripted night

await describe({
  name: 'the dependency group when one family of packages cannot move',
  children: [
    it({
      name: 'lands the Cargo locks and every pnpm package outside the family, and leaves no hold in any file',
      fn: async () => {
        const { effects, world, } = scriptedNight({},);
        const reports = await runDailyUpdate({
          effects,
          groups: dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },),
        },);
        expect(reports.at(-1,)?.outcome,).toBe('landed',);
        // The Cargo lock, the pnpm lock with everything outside the family moved, and the tightened workspace land in one
        // commit: what the night cost before this change was all three.
        expect(world.commits.at(-1,)?.paths,).toEqual([
          'pnpm-lock.yaml',
          'pnpm-workspace.yaml',
          'package/a/Cargo.lock',
        ],);
        /**
         The workspace file as the commit leaves it.
         */
        const workspace = world.files.get(`${REPOSITORY}/pnpm-workspace.yaml`,) ?? '';
        // Nothing pins the family in a file the commit carries: the hold is a retry, not a declaration.
        expect(workspace,).toContain('\'@luma.gl/engine\': \'>=9.4.2\'',);
        expect(workspace,).not.toContain(PINNED_ROW,);
        // The lock keeps the version the family was held at, and re-records the declarations the commit carries, so the
        // frozen install proves the pair before they land.
        expect(world.files.get(`${REPOSITORY}/pnpm-lock.yaml`,),).toContain('specifier: \'>=9.4.2\'\n      version: 9.4.2',);
      },
    },),
    it({
      name: 'says in the notice, the journal and the commit which packages it held, what each needs, and what ends it',
      fn: async () => {
        const { effects, world, } = scriptedNight({},);
        await runDailyUpdate({
          effects,
          groups: dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },),
        },);
        /**
         Everything the owner was told or would read in the night's commit.
         */
        const told = toldOf(world,);
        expect(told,).toContain('@luma.gl/engine',);
        expect(told,).toContain('9.4.2',);
        expect(told,).toContain('10.0.0',);
        // What each package needs, in pnpm's own ranges, and who needs it.
        expect(told,).toContain('~9.4.0',);
        expect(told,).toContain('@deck.gl/layers',);
        // What would end the hold.
        expect(told,).toContain('It ends when ',);
        expect(told,).toContain('@luma.gl/gltf',);
        // Said once, not once per command that met the conflict.
        expect(world.notifications.length,).toBe(1,);
        /**
         Journal lines naming the held family.
         */
        const saidAboutTheHold = world.logLines.filter(function namesTheHold(line,) {
          return line.includes('met a version conflict',);
        },);
        expect(saidAboutTheHold.length,).toBe(1,);
      },
    },),
    it({
      name: 'keeps the night the hold started, and takes the record away on a night the family moves again',
      fn: async () => {
        const { effects, world, } = scriptedNight({
          extraFiles: {
            '.cache/chromapm-daily-update-holds.json': JSON.stringify({
              holds: [{
                packages: ['@luma.gl/engine',],
                kept: { '@luma.gl/engine': '9.4.2', },
                firstHeldAt: '2026-11-29T22:55:39-05:00',
              },],
            },),
          },
        },);
        await runDailyUpdate({
          effects,
          groups: dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },),
        },);
        // The family still cannot move, so the record keeps the night it was first held, and the notice says it.
        expect(world.files.get(HOLD_RECORD,),).toContain('2026-11-29T22:55:39-05:00',);
        expect(toldOf(world,),).toContain('2026-11-29T22:55:39-05:00',);
        /**
         A second night: the same repository, with the record the first night wrote, and a family that moves.
         */
        const second = scriptedNight({
          extraFiles: { '.cache/chromapm-daily-update-holds.json': world.files.get(HOLD_RECORD,) ?? '', },
          familyCanMove: true,
        },);
        await runDailyUpdate({
          effects: second.effects,
          groups: dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },),
        },);
        expect(second.world.files.has(HOLD_RECORD,),).toBe(false,);
        expect(second.world.notifications,).toEqual([],);
        expect(second.world.files.get(`${REPOSITORY}/pnpm-lock.yaml`,),).toContain('version: 10.0.0',);
      },
    },),
    it({
      name: 'ignores a hold record under the retired file name and starts the hold this night',
      fn: async () => {
        const { effects, world, } = scriptedNight({
          extraFiles: {
            [`.cache/${RETIRED_HOLD_FILE}`]: JSON.stringify({
              holds: [{
                packages: ['@luma.gl/engine',],
                kept: { '@luma.gl/engine': '9.4.2', },
                firstHeldAt: '2026-11-29T22:55:39-05:00',
              },],
            },),
          },
        },);
        await runDailyUpdate({
          effects,
          groups: dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },),
        },);
        expect(world.files.get(HOLD_RECORD,),).toBeDefined();
        expect(world.files.get(HOLD_RECORD,),).not.toContain('2026-11-29T22:55:39-05:00',);
      },
    },),
    it({
      name: 'says the conflict names no package the lock can put back, and leaves the tail to land what it proves',
      fn: async () => {
        const { effects, world, } = scriptedNight({ unattributable: true, },);
        const reports = await runDailyUpdate({
          effects,
          groups: dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },),
        },);
        const dependencyGroup = reports.at(-1,);
        // The pnpm update is a soft step: its own files go back, and the tree its failed resolution left installed is
        // installed again from the lock those files went back to. The tail's own install then reuses the version that
        // lock names rather than the one the resolution failed on, so it goes through and the group lands what it
        // proves. Before the failed step installed again, this night failed at the tail's install instead, which is
        // the drift doc/troubleshooting/pnpm-frozen-install-validation-drift.md records.
        expect(dependencyGroup?.outcome,).toBe('landed',);
        expect([...(dependencyGroup?.committed ?? []),].toSorted(),).toEqual([
          'package/a/Cargo.lock',
          'pnpm-lock.yaml',
          'pnpm-workspace.yaml',
        ],);
        /**
         Everything the owner was told.
         */
        const told = toldOf(world,);
        expect(told,).toContain('the rest of the group went on',);
        expect(told,).toContain('@luma.gl/shadertoolkit',);
        // The group says what it could not do, rather than failing on a resolution with no word about a hold.
        expect(told,).toContain('could not be held',);
      },
    },),
    it({
      name: 'lands the rest and says the family could not be put back when the retry is refused too',
      fn: async () => {
        const { effects, world, } = scriptedNight({ refusesEvenHeld: true, },);
        const reports = await runDailyUpdate({
          effects,
          groups: dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },),
        },);
        /**
         The dependency group's report.
         */
        const dependencyGroup = reports.at(-1,);
        // The pnpm update is a soft step: its own files go back, the rest of the group still lands, and the second
        // refusal is said rather than swallowed.
        expect(dependencyGroup?.outcome,).toBe('landed',);
        expect(world.files.get(`${REPOSITORY}/pnpm-workspace.yaml`,),).not.toContain(PINNED_ROW,);
        /**
         Everything the owner was told.
         */
        const told = toldOf(world,);
        expect(told,).toContain('@luma.gl/engine',);
        expect(told,).toContain('did not let it through either',);
        expect(told,).toContain('the rest of the group went on',);
      },
    },),
    it({
      name: 'says the held step went through in the night\'s notice, whose only word about it is the hold\'s sentence',
      fn: async () => {
        const { effects, world, } = scriptedNight({},);
        await runDailyUpdate({
          effects,
          groups: dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },),
        },);
        /**
         The hold's own sentence, which the journal got from the hold.
         */
        const sentence = holdSentenceOf(world,);
        expect(sentence,).not.toBe('',);
        /**
         What the night's one notification said.
         */
        const body = world.notifications.at(-1,)?.body ?? '';
        // The step whose retry went through was not reported as a step that failed and lost its files.
        expect(body,).not.toContain('failed and its files were put back',);
        expect(body,).toContain(sentence,);
        expect(timesSaid({ text: body, part: sentence, },),).toBe(1,);
      },
    },),
    it({
      name: 'says the held step went through in the commit body, whose only word about it is the hold\'s sentence',
      fn: async () => {
        const { effects, world, } = scriptedNight({},);
        await runDailyUpdate({
          effects,
          groups: dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },),
        },);
        /**
         The hold's own sentence, which the journal got from the hold.
         */
        const sentence = holdSentenceOf(world,);
        expect(sentence,).not.toBe('',);
        /**
         The message of the night's one commit.
         */
        const message = world.commits.at(-1,)?.message ?? '';
        expect(message,).not.toContain('failed and its files were put back',);
        expect(message,).toContain(sentence,);
        expect(timesSaid({ text: message, part: sentence, },),).toBe(1,);
      },
    },),
    it({
      name: 'leaves the lock the retried command wrote to the tail, whose plain install lands it in the commit',
      fn: async () => {
        const { effects, world, } = scriptedNight({},);
        await runDailyUpdate({
          effects,
          groups: dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },),
        },);
        // The tail read the lock the retried command wrote, with the family pinned where the retry ran it, rather than
        // the lock the night began with.
        expect(world.lockSeenByTheTail,).not.toBe(LOCK,);
        expect(world.lockSeenByTheTail,).toContain(PINNED_LOCK_ROW,);
        // The tail's plain install re-records what the workspace declares, and the commit carries that pair.
        expect(world.commits.at(-1,)?.paths,).toContain('pnpm-lock.yaml',);
        expect(world.files.get(`${REPOSITORY}/pnpm-lock.yaml`,),).toContain(RECORDED_LOCK_ROW,);
      },
    },),
  ],
},);

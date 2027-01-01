/**
 The Clippy runs the Rust lint job makes for a crate's code that Linux does not compile: which systems the crate has such
 code for, and whether its own Clippy target covers one, the excuse list leaves one out, or the job runs Clippy for it.

 A crate is found by its sources, so one that gains such code is linted without anyone naming it. The job runs the
 crate's own Clippy commands again with `--target` naming the system, which needs no machine of that system because
 Clippy links nothing. A dependency whose build script compiles C for the target does stop such a run; the crate then
 declares its own Clippy target for the system, or names why it is not linted in `unit_test_exempt_packages.json`.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { join, } from 'node:path';

import type { CrateLintTargets, } from './ci-push-checks-rust-lint-job-targets.ts';
import {
  readTextIfPresent,
  runProgram,
} from './github-actions-step-support.ts';
import {
  EXCUSE_LIST,
  excuseListOf,
  type Excuse,
} from './package-test-kinds-excuses.ts';
import {
  crateSourcePathsOf,
  OTHER_SYSTEMS,
  otherSystemPlacesOf,
  type OtherSystem,
  type OtherSystemPlace,
} from './rust-code-for-other-systems.ts';
import {
  excuseKeepsMacReach,
  RELEASE_REGISTRY_PATH,
  releasedMacReachOf,
  releasedProgramFoldersOf,
  type ReleasedMacReach,
  type ReleasedMacReachEntry,
} from './rust-released-mac-programs.ts';

//region What a crate needs beside its own targets

/**
 One place of a crate that holds code another system compiles, with its file.
 */
export type CratePlace = OtherSystemPlace & {
  /**
   The source, from the crate folder.
   */
  readonly path: string;
};

/**
 What the job does about one system a crate has its own code for, or leaves it without a macOS run.
 */
export type OtherSystemLint =
  & {
      /**
       The system.
       */
    readonly system: OtherSystem;
      /**
       The place that shows the crate has code for it, when its sources have one.
       */
    readonly place?: CratePlace;
      /**
       The released Mac program that reaches it, when one does.
       */
    readonly reach?: ReleasedMacReachEntry;
  }
    & (
    | {
        /**
         The crate declares a Clippy target for the system, which its own tasks have run.
         */
      readonly kind: 'declared';
    }
      | {
          /**
           The excuse list leaves the system out.
           */
        readonly kind: 'excused';
          /**
           The reason it gives.
           */
        readonly why: string;
      }
      | {
          /**
           The job runs Clippy for the system.
           */
        readonly kind: 'run';
          /**
           The cargo arguments of each run.
           */
        readonly commands: readonly (readonly string[])[];
      }
      | {
          /**
           The excuse list contradicts a released Mac program reaching the crate.
           */
        readonly kind: 'refused';
          /**
           What is wrong and both ways out.
           */
        readonly problem: string;
      }
    );

/**
 Why a reached crate's excuse is refused, naming the program, the way to the crate and both ways out.

 @param folder - the reached crate's folder

 @param system - the system

 @param reach - the released program that reaches it and the way

 @param why - the excuse's words

 @returns the refusal

 @example
 ```ts
 refusalOf({ folder: 'package/a/core', system: OTHER_SYSTEMS[1]!, reach: { program: 'package/b/cli', way: ['package/b/cli', 'package/a/core'] }, why: 'no program for macOS uses it' });
 ```
 */
function refusalOf({
  folder,
  system,
  reach,
  why,
}: {
  readonly folder: string;
  readonly system: OtherSystem;
  readonly reach: ReleasedMacReachEntry;
  readonly why: string;
},): string {
  return `${folder} is reached for macOS by the released program ${reach.program} through ${reach.way.join(' -> ',)}, so its ${system.excuseKind} excuse "${why}" does not hold; move the dependency under [target.'cfg(target_os = "linux")'.dependencies] or make the crate compile for the Mac`;
}

/**
 The command run for a crate whose Clippy target names no cargo command, as one that starts cargo through a script.
 */
export const DEFAULT_CLIPPY_COMMAND: readonly string[] = [
  'clippy',
  '--locked',
  '--all-targets',
  '--',
  '--deny',
  'warnings',
];

/**
 The argument after which a cargo command names the compiler target it builds for.
 */
const TARGET_FLAG = '--target';

/**
 The argument after which cargo passes the words to the compiler.
 */
const COMPILER_WORDS_FLAG = '--';

/**
 One cargo command for another compiler target: without the target it named, with this one.

 @param command - the command's arguments

 @param triple - the compiler target

 @returns the arguments

 @example
 ```ts
 forTriple({ command: ['clippy', '--', '-D', 'warnings'], triple: 'aarch64-apple-darwin' });
 // ['clippy', '--target', 'aarch64-apple-darwin', '--', '-D', 'warnings']
 ```
 */
function forTriple({
  command,
  triple,
}: {
  readonly command: readonly string[];
  readonly triple: string;
},): readonly string[] {
  /**
   The command without any target of its own.
   */
  const bare = command.filter(function isNotTarget(
    word,
    at,
  ): boolean {
    return (word !== TARGET_FLAG) && (command[at - 1] !== TARGET_FLAG)
      && (!word.startsWith(`${TARGET_FLAG}=`,));
  },);
  /**
   Where the words for the compiler begin, or the end.
   */
  const wordsAt = bare.includes(COMPILER_WORDS_FLAG,) ? bare.indexOf(COMPILER_WORDS_FLAG,) : bare.length;
  return [
    ...bare.slice(
      0,
      wordsAt,
    ),
    TARGET_FLAG,
    triple,
    ...bare.slice(wordsAt,),
  ];
}

/**
 The Clippy runs for one compiler target, made from a crate's own Clippy commands, so its features and denials stay.

 @param commands - the cargo arguments of the crate's Clippy commands

 @param triple - the compiler target

 @returns the arguments of each run, each once

 @example
 ```ts
 clippyCommandsFor({ commands: [['clippy', '--all-targets']], triple: 'x86_64-pc-windows-msvc' });
 ```
 */
export function clippyCommandsFor({
  commands,
  triple,
}: {
  readonly commands: readonly (readonly string[])[];
  readonly triple: string;
},): readonly (readonly string[])[] {
  /**
   The commands that name no target of their own, which are the ones for the job's machine.
   */
  const own = commands.filter(function namesNoTarget(command,): boolean {
    return !command.includes(TARGET_FLAG,);
  },);
  /**
   What the runs are made from.
   */
  const from = own.length > 0 ? own : commands.length > 0 ? commands : [DEFAULT_CLIPPY_COMMAND,];
  return [
    ...new Map(from.map(function retargeted(command,): [
      string,
      readonly string[],
    ] {
      /**
       The run made from this command.
       */
      const made = forTriple({
        command,
        triple,
      },);
      return [
        made.join(' ',),
        made,
      ];
    },),)
      .values(),
  ];
}

/**
 What the job does about each system one crate has its own code for.

 @param folder - the crate folder

 @param places - the places of its sources that hold code for another system

 @param targets - its lint targets

 @param excuses - the entries of the excuse list

 @returns one entry a system it has code for, none for a crate with none

 @example
 ```ts
 otherSystemLintsOf({ folder: 'package/a/b', places: [], targets, excuses: [] }); // []
 ```
 */
export function otherSystemLintsOf({
  folder,
  places,
  targets,
  excuses,
  macReach = new Map(),
}: {
  readonly folder: string;
  readonly places: readonly CratePlace[];
  readonly targets: CrateLintTargets;
  readonly excuses: readonly Excuse[];
  readonly macReach?: ReleasedMacReach;
},): readonly OtherSystemLint[] {
  return OTHER_SYSTEMS.flatMap(function lintOfSystem(system,): readonly OtherSystemLint[] {
    /**
     The first place with code for it.
     */
    const place = places.find(function isOfSystem(one,): boolean {
      return one.system === system.id;
    },);
    /**
     The released Mac program that reaches the crate, when one does.
     */
    const reach = system.id === 'macos' ? macReach.get(folder,) : undefined;
    if ((place === undefined) && (reach === undefined)) return [];
    /**
     What shows the crate needs the run.
     */
    const shown = {
      ...(place === undefined ? {} : { place, }),
      ...(reach === undefined ? {} : { reach, }),
    };
    /**
     Whether the crate's own Clippy targets name a target of this system.
     */
    const declared = targets.compilerTargets
      .some(function isOfSystem(triple,): boolean {
        return triple.includes(system.tripleMarker,);
      },);
    /**
     The entry that leaves it out.
     */
    const excuse = excuses.find(function leavesOut(one,): boolean {
      return (one.folder === folder) && (one.kind === system.excuseKind);
    },);
    if ((reach !== undefined) && (excuse !== undefined) && !excuseKeepsMacReach({ why: excuse.why, },)) {
      return [{
        kind: 'refused',
        system,
        ...shown,
        problem: refusalOf({
          folder,
          system,
          reach,
          why: excuse.why,
        },),
      },];
    }
    if (declared) return [{
      kind: 'declared',
      system,
      ...shown,
    },];
    if (excuse !== undefined) return [{
      kind: 'excused',
      system,
      ...shown,
      why: excuse.why,
    },];
    return [{
      kind: 'run',
      system,
      ...shown,
      commands: clippyCommandsFor({
        commands: targets.clippyCommands,
        triple: system.triple,
      },),
    },];
  },);
}

//endregion What a crate needs beside its own targets

//region Reading one crate of the checkout

/**
 What the job does about each system one crate has its own code for.
 */
export type CrateOtherSystemReader = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly targets: CrateLintTargets;
  readonly macReach: ReleasedMacReach;
},) => Promise<readonly OtherSystemLint[]>;

/**
 Each path crate the released Mac programs reach, read from the checkout's registry and one `cargo metadata` call a
 program.

 @param cwd - the checkout root

 @returns each reached crate's folder, with its first program and way

 @throws Error when the registry is not JSON, a released program has no lock, or Cargo cannot read one program

 @example
 ```ts
 await readReleasedMacReachOfCheckout({ cwd: process.cwd() });
 ```
 */
export async function readReleasedMacReachOfCheckout({ cwd, }: { readonly cwd: string; },): Promise<ReleasedMacReach> {
  /**
   The release registry's text, empty when the checkout holds none.
   */
  const registryText = await readTextIfPresent(join(
    cwd,
    RELEASE_REGISTRY_PATH,
  ),);
  /**
   The programs the registry lists for the Mac.
   */
  const programs = releasedProgramFoldersOf({ text: registryText, },);
  if (programs.length === 0) return new Map();
  /**
   The macOS compiler target the metadata is filtered to.
   */
  const macos = OTHER_SYSTEMS.find(function isMac(system,): boolean {
    return system.id === 'macos';
  },);
  if (macos === undefined) return new Map();
  /**
   Each program's metadata answer.
   */
  const answers = await Promise.all(programs.map(async function metadataOfProgram(program: string,): Promise<readonly [string, unknown]> {
    /**
     What Cargo printed.
     */
    const answer = await runProgram({
      file: 'cargo',
      args: [
        'metadata',
        '--format-version',
        '1',
        '--locked',
        '--offline',
        '--filter-platform',
        macos.triple,
        '--manifest-path',
        join(
          program,
          'Cargo.toml',
        ),
      ],
      cwd,
      captureStdout: true,
      captureStderr: true,
    },);
    if (answer.status !== 0) {
      throw new Error(`cargo metadata for ${program} ended with exit status ${String(answer.status,)}: ${answer.stderr.trim()}`,);
    }
    return [program, JSON.parse(answer.stdout,) as unknown,];
  },),);
  return releasedMacReachOf({
    registryText,
    metadataByProgram: new Map(answers,),
    repoRoot: cwd,
  },);
}

/**
 The places of one crate's tracked sources that hold code for another system.

 @param folder - the crate folder

 @param cwd - the checkout root

 @returns the places, in the order of the files

 @throws Error when Git cannot list the folder

 @example
 ```ts
 await cratePlacesOf({ folder: 'package/a/b', cwd: process.cwd() });
 ```
 */
export async function cratePlacesOf({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<readonly CratePlace[]> {
  /**
   What Git tracks in the folder, one NUL-ended path a file.
   */
  const listed = await runProgram({
    file: 'git',
    args: [
      'ls-files',
      '-z',
      '--',
      folder,
    ],
    cwd,
    captureStdout: true,
  },);
  if (listed.status !== 0) throw new Error(`git ls-files of ${folder} ended with exit status ${String(listed.status,)}`,);
  /**
   The crate's own sources.
   */
  const paths = crateSourcePathsOf({
    folder,
    paths: listed.stdout
      .split('\0',)
      .filter(function isPath(path,): boolean {
        return path !== '';
      },),
  },);
  /**
   The places of each source.
   */
  const places = await Promise.all(paths.map(async function placesOfSource(path,): Promise<readonly CratePlace[]> {
    return otherSystemPlacesOf({ sourceText: await readTextIfPresent(join(
      cwd,
      path,
    ),), },)
      .map(function withPath(place,): CratePlace {
        return {
          ...place,
          path: path.slice(folder.length + 1,),
        };
      },);
  },),);
  return places.flat();
}

/**
 What the job does about each system one crate of the checkout has its own code for.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param targets - its lint targets

 @param macReach - each crate a released Mac program reaches, read from the checkout when left out

 @returns one entry a system it has code for or a released Mac program reaches

 @throws Error when Git cannot list the folder, the excuse list is not JSON or Cargo cannot read a released program

 @example
 ```ts
 await otherSystemLintsOfCrate({ folder: 'package/a/b', cwd: process.cwd(), targets });
 ```
 */
export async function otherSystemLintsOfCrate({
  folder,
  cwd,
  targets,
  macReach,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly targets: CrateLintTargets;
  readonly macReach?: ReleasedMacReach;
},): Promise<readonly OtherSystemLint[]> {
  /**
   The excuse list's text, empty when the checkout holds none.
   */
  const list = await readTextIfPresent(join(
    cwd,
    EXCUSE_LIST,
  ),);
  return otherSystemLintsOf({
    folder,
    places: await cratePlacesOf({
      folder,
      cwd,
    },),
    targets,
    excuses: list === '' ? [] : excuseListOf({ text: list, },)
      .excuses,
    macReach: macReach ?? await readReleasedMacReachOfCheckout({ cwd, },),
  },);
}

//endregion Reading one crate of the checkout

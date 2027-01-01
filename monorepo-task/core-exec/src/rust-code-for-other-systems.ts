/**
 Which of a Rust crate's code only another system than Linux compiles, read from the `cfg` attributes of its sources, so
 the Rust lint job knows which crates to run Clippy over once more, and for which system.

 The job lints each crate on Linux, for Linux. Code behind a predicate that is false there and may hold for another
 system is never read by that run. A predicate is read in three values: what the compiler target decides (`windows`,
 `unix` and the `target_*` names) is true or false, and everything else (a feature, `test`, a custom name) is unknown.
 So `all(windows, feature = "a")` needs the Windows run, and `any(windows, test)` does not, because the Linux run over all
 targets reads it.

 A file that begins with an inner `#![cfg(...)]` is compiled only where that predicate holds, so nothing in it counts for a
 system it leaves out: in a file for Linux alone, `target_arch = "aarch64"` means Linux on arm64 and not macOS.

 Nothing is expanded or resolved: `cfg!(...)` is compiled for every target and is not asked, and a `cfg_select!` is
 counted as holding code for every other system, so it is never passed over.

 Imports only sibling files that import nothing, because the Rust lint job runs it with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import {
  predicateAt,
  type CfgFacts,
} from './rust-cfg-predicate-for-targets.ts';
import {
  rustTokensOf,
  type RustToken,
} from './package-test-kinds-rust-tokens.ts';

//region The systems

/**
 A system the push checks lint Rust for beside Linux.
 */
export type OtherSystemId = 'windows' | 'macos';

export type { CfgFacts, } from './rust-cfg-predicate-for-targets.ts';

/**
 One system Rust is linted for beside Linux.
 */
export type OtherSystem = {
  /**
   The system.
   */
  readonly id: OtherSystemId;
  /**
   The compiler target Clippy is run for.
   */
  readonly triple: string;
  /**
   The part every compiler target of the system holds, by which a crate's own Clippy command for it is known.
   */
  readonly tripleMarker: string;
  /**
   The kind an entry of the excuse list names to leave one crate without this run.
   */
  readonly excuseKind: string;
  /**
   What `rustc --print cfg --target <triple>` says of the names a target decides.
   */
  readonly facts: CfgFacts;
};

/**
 The compiler target the Rust lint job runs on, which its Linux run reads code for.
 */
export const LINUX_TRIPLE = 'x86_64-unknown-linux-gnu';

/**
 What {@link LINUX_TRIPLE} sets of the names a target decides.
 */
export const LINUX_FACTS: CfgFacts = {
  target_abi: '',
  target_arch: 'x86_64',
  target_endian: 'little',
  target_env: 'gnu',
  target_family: 'unix',
  target_os: 'linux',
  target_pointer_width: '64',
  target_vendor: 'unknown',
};

/**
 The systems Rust is linted for beside Linux: the ones this repository ships to, on the compiler targets its releases
 build (`releaseTargets` of `package/crate-release/cli`). Apple targets are arm64 only.
 */
export const OTHER_SYSTEMS: readonly OtherSystem[] = [
  {
    id: 'windows',
    triple: 'x86_64-pc-windows-msvc',
    tripleMarker: '-windows-',
    excuseKind: 'rust-windows-clippy',
    facts: {
      target_abi: '',
      target_arch: 'x86_64',
      target_endian: 'little',
      target_env: 'msvc',
      target_family: 'windows',
      target_os: 'windows',
      target_pointer_width: '64',
      target_vendor: 'pc',
    },
  },
  {
    id: 'macos',
    triple: 'aarch64-apple-darwin',
    tripleMarker: '-apple-darwin',
    excuseKind: 'rust-macos-clippy',
    facts: {
      target_abi: '',
      target_arch: 'aarch64',
      target_endian: 'little',
      target_env: '',
      target_family: 'unix',
      target_os: 'macos',
      target_pointer_width: '64',
      target_vendor: 'apple',
    },
  },
];

//endregion The systems

//region The code of one source

/**
 The macros that choose code by predicates written outside an attribute.
 */
const CHOOSING_MACROS: ReadonlySet<string> = new Set([
  'cfg_match',
  'cfg_select',
],);

/**
 One place that holds code only another system compiles.
 */
export type OtherSystemPlace = {
  /**
   The system that compiles it.
   */
  readonly system: OtherSystemId;
  /**
   The predicate or macro as the source writes it.
   */
  readonly predicate: string;
  /**
   Its line.
   */
  readonly line: number;
};

/**
 The text of a source between two tokens, on one line.

 @param sourceText - the source

 @param first - the first token

 @param last - the last token

 @returns the text

 @example
 ```ts
 writtenText({ sourceText: 'cfg(unix)', first, last }); // 'cfg(unix)'
 ```
 */
function writtenText({
  sourceText,
  first,
  last,
}: {
  readonly sourceText: string;
  readonly first: RustToken;
  readonly last: RustToken;
},): string {
  return sourceText.slice(
    first.at,
    last.at + 1,
  )
    .split('\n',)
    .map(function trimmed(line,): string {
      return line.trim();
    },)
    .join(' ',);
}

/**
 The first place in one source for each other system that compiles code there and Linux does not.

 @param sourceText - the source

 @returns at most one place a system, in the order the systems are listed

 @example
 ```ts
 otherSystemPlacesOf({ sourceText: '#[cfg(windows)]\nfn a() {}' });
 // [{ system: 'windows', predicate: 'cfg(windows)', line: 1 }]
 ```
 */
export function otherSystemPlacesOf({ sourceText, }: { readonly sourceText: string; },): readonly OtherSystemPlace[] {
  // A source that never writes the three letters holds no predicate and no choosing macro, and is not tokenized.
  if (!sourceText.includes('cfg',)) return [];
  /**
   The file's tokens.
   */
  const tokens = rustTokensOf({ sourceText, },);
  /**
   The place found for each system, the first one found.
   */
  const found = new Map<OtherSystemId, OtherSystemPlace>();
  /**
   The systems the file itself leaves out, by a `cfg` among the inner attributes it begins with.
   */
  const leftOut = new Set<OtherSystemId>();
  /**
   The targets every predicate is read for, Linux first.
   */
  const targets = [
    LINUX_FACTS,
    ...OTHER_SYSTEMS.map(function factsOf(system,): CfgFacts {
      return system.facts;
    },),
  ];
  /**
   Keeps the first place of one system.

   @param system - the system

   @param first - the first token of what is written

   @param last - its last token

   @example
   ```ts
   keep({ system: 'windows', first, last });
   ```
   */
  function keep({
    system,
    first,
    last,
  }: {
    readonly system: OtherSystemId;
    readonly first: RustToken;
    readonly last: RustToken;
  },): void {
    if (found.has(system,) || leftOut.has(system,)) return;
    /**
     What is written from the name to the end of the predicate.
     */
    const written = writtenText({
      sourceText,
      first,
      last,
    },);
    found.set(
      system,
      {
        system,
        // The predicate of a `cfg_attr` ends before its attributes, which are left out.
        predicate: (first.text === 'cfg_attr') ? `${written}, …)` : written,
        line: sourceText.slice(
          0,
          first.at,
        )
          .split('\n',)
          .length,
      },
    );
  }
  /**
   The bracket depth of the attribute the cursor stands in, 0 outside one, the cursor, and whether only inner attributes
   came before it, which are the ones that speak for the whole file.
   */
  const state = {
    depth: 0,
    at: 0,
    atFileStart: true,
  };
  while (state.at < tokens.length) {
    /**
     Token under the cursor.
     */
    const token = tokens[state.at];
    if (token === undefined) break;
    if (state.depth === 0) {
      /**
       Where the bracket of an attribute would open, past the `!` of an inner one.
       */
      const openAt = tokens[state.at + 1]
        ?.text
        === '!' ? state.at + 2 : state.at + 1;
      /**
       Whether an attribute begins here.
       */
      const opensAttribute = (token.text === '#') && (tokens[openAt]
        ?.text
        === '[');
      state.atFileStart &&= opensAttribute && (openAt === (state.at + 2));
      if (opensAttribute) {
        state.depth = 1;
        state.at = openAt + 1;
        continue;
      }
      /**
       The `!` that makes a choosing macro's name a call.
       */
      const bang = tokens[state.at + 1];
      if (CHOOSING_MACROS.has(token.text,) && (bang?.text === '!')) for (const system of OTHER_SYSTEMS) keep({
        system: system.id,
        first: token,
        last: bang,
      },);
    }
    else if (token.text === '[') state.depth += 1;
    else if (token.text === ']') state.depth -= 1;
    else if (((token.text === 'cfg') || (token.text === 'cfg_attr')) && (tokens[state.at + 1]
      ?.text
      === '(')) {
      /**
       What the predicate holds for Linux and for each other system.
       */
      const {
        truths: [linux, ...others],
        end,
      } = predicateAt({
        tokens,
        at: state.at + 1,
        targets,
      },);
      /**
       Whether this `cfg` stands by itself in an inner attribute the file begins with.
       */
      const ofWholeFile = state.atFileStart
        && (token.text === 'cfg')
        && (tokens[state.at - 1]
          ?.text
          === '[');
      if (ofWholeFile) {
        for (const [index, system,] of OTHER_SYSTEMS.entries()) {
          if (others[index] === 'no') leftOut.add(system.id,);
        }
      }
      if (linux === 'no') {
        for (const [index, system,] of OTHER_SYSTEMS.entries()) {
          if (others[index] === 'no') continue;
          keep({
            system: system.id,
            first: token,
            last: tokens[end] ?? token,
          },);
        }
      }
    }
    state.at += 1;
  }
  return OTHER_SYSTEMS.flatMap(function placeOfSystem(system,): readonly OtherSystemPlace[] {
    /**
     The place found for it.
     */
    const place = found.get(system.id,);
    return place === undefined ? [] : [place,];
  },);
}

//endregion The code of one source

//region The sources of one crate

/**
 The names a crate's manifest goes by: the second is a planted crate's, which Cargo must not take for a crate of the
 repository.
 */
const MANIFEST_NAMES: ReadonlySet<string> = new Set([
  'Cargo.toml',
  'Cargo.toml.fixture',
],);

/**
 The Rust sources one crate compiles for its target, among the tracked paths: every `.rs` file of its folder that is not
 another crate's and not its build script, which is compiled for the machine that builds and never for the target.

 @param folder - the crate folder

 @param paths - tracked paths, those of the folder among them

 @returns the sources, in the order given

 @example
 ```ts
 crateSourcePathsOf({ folder: 'package/a/b', paths: ['package/a/b/src/lib.rs'] }); // ['package/a/b/src/lib.rs']
 ```
 */
export function crateSourcePathsOf({
  folder,
  paths,
}: {
  readonly folder: string;
  readonly paths: readonly string[];
},): readonly string[] {
  /**
   The folders inside this one that hold a crate of their own, a test's planted crate with its manifest set aside included.
   */
  const nested = paths.filter(function isNestedManifest(path,): boolean {
    return path.startsWith(`${folder}/`,) && MANIFEST_NAMES.has(posix.basename(path,),)
      && (posix.dirname(path,) !== folder);
  },)
    .map(function folderOfManifest(path,): string {
      return `${posix.dirname(path,)}/`;
    },);
  return paths.filter(function isOwnSource(path,): boolean {
    return path.startsWith(`${folder}/`,) && path.endsWith('.rs',)
      && (path !== `${folder}/build.rs`)
      && (!nested.some(function holds(prefix,): boolean {
        return path.startsWith(prefix,);
      },));
  },);
}

//endregion The sources of one crate

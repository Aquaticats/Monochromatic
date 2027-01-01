/**
 Which path crates the released Mac programs reach, read from the `Cargo.toml` texts of a checkout, and the refusals of
 excuses that do not hold for a reached crate.

 The tables read are those Cargo builds for the Mac: `dependencies`, `build-dependencies`, a workspace's dependencies,
 and the same under a target whose predicate holds for the Mac. Test-only tables are left out.

 Imports only `node:` builtins and sibling modules that do, because the check runs it with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import { quotedValueAfter, } from './ci-push-checks-cargo-tables.ts';
import { cargoFolderOf, } from './ci-push-checks-manifests.ts';
import { excuseListOf, } from './package-test-kinds-excuses.ts';
import { rustTokensOf, } from './package-test-kinds-rust-tokens.ts';
import { predicateAt, } from './rust-cfg-predicate-for-targets.ts';
import {
  OTHER_SYSTEMS,
  type OtherSystem,
} from './rust-code-for-other-systems.ts';
import {
  excuseKeepsMacReach,
  MAC_CLIPPY_EXCUSE_KIND,
  macRefusalOf,
  releasedProgramFoldersOf,
  type ReleasedMacReach,
  type ReleasedMacReachEntry,
} from './rust-released-mac-programs.ts';

//region Constants

/**
 The folder a crate manifest sits in.
 */
const MANIFEST_NAME = 'Cargo.toml';

/**
 The table names whose `path =` entries Cargo builds for the Mac.
 */
const MAC_DEPENDENCY_TABLES: readonly string[] = [
  'dependencies',
  'build-dependencies',
  'workspace.dependencies',
];

/**
 The text that marks a test-only dependency table.
 */
const TEST_DEPENDENCY_TABLE = 'dev-dependencies';

//endregion Constants

//region Reading one manifest's Mac dependencies

/**
 The macOS target whose `cfg` facts decide which target table holds.

 @returns its entry in the table of other systems

 @throws Error when the table holds none
 */
function macosSystemOf(): OtherSystem {
  /**
   The entry of the macOS system.
   */
  const macos = OTHER_SYSTEMS.find(function isMac(system,): boolean {
    return system.id === 'macos';
  },);
  if (macos === undefined) throw new Error('the table of other systems holds no macOS',);
  return macos;
}

/**
 The macOS target whose `cfg` facts decide which target table holds.
 */
const MACOS_SYSTEM = macosSystemOf();

/**
 Whether one Cargo table name is one Cargo builds for the Mac.

 @param table - the table name from a header, without its brackets

 @returns whether its `path =` entries are dependencies the Mac build reaches

 @example
 ```ts
 isMacDependencyTable('target.cfg(unix).dependencies'); // false, before its target is read
 isMacDependencyTable('dependencies.foo'); // true
 ```
 */
function isMacDependencyTable(table: string,): boolean {
  if (table.includes(TEST_DEPENDENCY_TABLE,)) return false;
  return MAC_DEPENDENCY_TABLES.some(function isTable(name: string,): boolean {
    return (table === name) || table.startsWith(`${name}.`,);
  },);
}

/**
 Whether a target table's condition holds for the Mac.

 @param condition - the condition between `target.` and the dependency table

 @returns whether the table holds for the Mac

 @example
 ```ts
 targetHoldsForMac('cfg(target_os = "linux")'); // false
 targetHoldsForMac('cfg(unix)'); // true
 ```
 */
function targetHoldsForMac(condition: string,): boolean {
  if (!condition.startsWith('cfg(',)) return condition.includes(MACOS_SYSTEM.tripleMarker,);
  /**
   The predicate's tokens.
   */
  const tokens = rustTokensOf({ sourceText: condition, },);
  /**
   The parenthesis of `cfg(`.
   */
  const openAt = tokens.findIndex(function isOpen(token,): boolean {
    return token.text === '(';
  },);
  if (openAt === (-1)) return false;
  /**
   What the predicate holds for the Mac.
   */
  const { truths, } = predicateAt({
    tokens,
    at: openAt,
    targets: [MACOS_SYSTEM.facts,],
  },);
  return truths[0] !== 'no';
}

/**
 Whether one header's table is one Cargo builds for the Mac.

 @param header - the text between a header's brackets

 @returns whether its lines are Mac dependencies

 @example
 ```ts
 headerHoldsForMac('target.\'cfg(unix)\'.dependencies'); // true
 ```
 */
function headerHoldsForMac(header: string,): boolean {
  if (!header.startsWith('target.',)) return isMacDependencyTable(header,);
  /**
   The text after `target.`.
   */
  const rest = header.slice('target.'.length,);
  /**
   The first character, which quotes a condition written as a TOML literal.
   */
  const first = rest.charAt(0,);
  /**
   Whether the condition stands in a TOML literal.
   */
  const quoted = ((first === '\'')) || ((first === '"'));
  /**
   Where the condition ends and the dot before the table begins.
   */
  const conditionEnd = quoted
    ? rest.indexOf(
      first,
      1,
    )
    : rest.indexOf('.',);
  if (conditionEnd <= 0) return false;
  /**
   The condition.
   */
  const condition = rest.slice(
    quoted ? 1 : 0,
    conditionEnd,
  );
  /**
   The table after the condition.
   */
  const table = rest.slice(conditionEnd + 2,);
  if (!isMacDependencyTable(table,)) return false;
  return targetHoldsForMac(condition,);
}

//endregion Reading one manifest's Mac dependencies

//region Closing the reach over manifests

/**
 One crate manifest as the closure reads it.
 */
export type ManifestText = {
  /**
   The manifest's path from the checkout root.
   */
  readonly path: string;
  /**
   The manifest's text.
   */
  readonly text: string;
};

/**
 Whether one dependency line marks its entry optional.

 @param line - the trimmed line

 @returns whether it says `optional = true`

 @example
 ```ts
 isOptionalDependencyLine('a = { path = "../a", optional = true }'); // true
 ```
 */
function isOptionalDependencyLine(line: string,): boolean {
  /**
   The line without spaces.
   */
  const squashed = line.replaceAll(
    ' ',
    '',
  );
  return (squashed === 'optional=true') || (squashed.includes(',optional=true',));
}

/**
 Each path crate the released Mac programs reach from the commit's `Cargo.toml` texts.

 @param registryText - the release registry's text

 @param manifests - each crate manifest's path and text

 @returns each reached crate's folder, with the first program in order that reaches it and its way

 @throws SyntaxError when the registry text is not JSON

 @example
 ```ts
 releasedMacClosureOfManifests({ registryText: '{}', manifests: [] });
 ```
 */
export function releasedMacClosureOfManifests({
  registryText,
  manifests,
}: {
  readonly registryText: string;
  readonly manifests: readonly ManifestText[];
},): ReleasedMacReach {
  /**
   Each crate's manifest text, by crate folder.
   */
  const textOfFolder = new Map<string, string>();
  for (const manifest of manifests) {
    if (posix.basename(manifest.path,) !== MANIFEST_NAME) continue;
    textOfFolder.set(
      posix.dirname(manifest.path,),
      manifest.text,
    );
  }
  /**
   Each crate's Mac path dependencies, by crate folder.
   */
  const declares = new Map<string, readonly string[]>();
  for (const [folder, text,] of textOfFolder) {
    /**
     The dependency folders declared in this manifest.
     */
    const folders: string[] = [];
    /**
     Whether the current table is one Cargo builds for the Mac.
     */
    let active = false;
    for (const line of text.split('\n',)) {
      /**
       The line with its leading and trailing whitespace removed.
       */
      const trimmed = line.trim();
      if ((trimmed === '') || trimmed.startsWith('#',)) continue;
      if (trimmed.startsWith('[',)) {
        /**
         The header's own text between its brackets.
         */
        const header = trimmed.startsWith('[[',)
          ? ''
          : trimmed.replaceAll(
            '[',
            '',
          )
            .replaceAll(
            ']',
            '',
            )
            .trim();
        active = (header !== '') && headerHoldsForMac(header,);
        continue;
      }
      if (!active) continue;
      // An optional dependency is only reached when a feature turns it on, which a manifest alone does not say.
      if (isOptionalDependencyLine(trimmed,)) continue;
      /**
       The path this line declares, or an empty string.
       */
      const entry = quotedValueAfter({
        line: trimmed,
        key: 'path',
      },);
      if (entry === '') continue;
      /**
       The declared folder, when it names a package folder.
       */
      const declared = cargoFolderOf({
        from: folder,
        entry,
      },);
      if (declared !== '') folders.push(declared,);
    }
    declares.set(
      folder,
      [...new Set(folders,),],
    );
  }
  /**
   Each reached crate with its program and way, the first program in order winning.
   */
  const reach = new Map<string, ReleasedMacReachEntry>();
  for (const program of releasedProgramFoldersOf({ text: registryText, },)) {
    if (!textOfFolder.has(program,)) continue;
    /**
     The way to each folder reached from this program, as crate folders.
     */
    const wayOf = new Map<string, readonly string[]>([
      [
        program,
        [program,],
      ],
    ],);
    /**
     The folders still to follow.
     */
    const pending = [program,];
    while (pending.length > 0) {
      /**
       The next folder in the queue.
       */
      const current = pending.shift();
      if (current === undefined) break;
      /**
       The way to it.
       */
      const way = wayOf.get(current,) ?? [];
      for (const next of declares.get(current,) ?? []) {
        if (wayOf.has(next,)) continue;
        wayOf.set(
          next,
          [
            ...way,
            next,
          ],
        );
        pending.push(next,);
      }
    }
    for (const [folder, way,] of wayOf) {
      if (reach.has(folder,)) continue;
      reach.set(
        folder,
        {
          program,
          way,
        },
      );
    }
  }
  return reach;
}

/**
 The refusals of an excuse list for the path crates the released Mac programs reach.

 @param registryText - the release registry's text

 @param excuseListText - the excuse list's text

 @param manifests - each crate manifest's path and text

 @returns one refusal for each reached crate whose `rust-macos-clippy` excuse is not a C library that cannot be built for
 the Mac

 @throws SyntaxError when the registry text or the excuse list text is not JSON

 @example
 ```ts
 releasedMacRefusalsOf({ registryText: '{}', excuseListText: '{}', manifests: [] });
 ```
 */
export function releasedMacRefusalsOf({
  registryText,
  excuseListText,
  manifests,
}: {
  readonly registryText: string;
  readonly excuseListText: string;
  readonly manifests: readonly ManifestText[];
},): readonly string[] {
  /**
   The excuse list's entries.
   */
  const { excuses, } = excuseListOf({ text: excuseListText, },);
  /**
   The refusals found so far.
   */
  const refusals: string[] = [];
  for (const [folder, reach,] of releasedMacClosureOfManifests({
    registryText,
    manifests,
  },)) {
    for (const excuse of excuses) {
      if ((excuse.kind !== MAC_CLIPPY_EXCUSE_KIND) || (excuse.folder !== folder)) continue;
      if (excuseKeepsMacReach({ why: excuse.why, },)) continue;
      refusals.push(macRefusalOf({
        folder,
        excuseKind: excuse.kind,
        reach,
        why: excuse.why,
      },),);
    }
  }
  return refusals;
}

//endregion Closing the reach over manifests

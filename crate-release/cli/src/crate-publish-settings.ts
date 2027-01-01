/**
 What the publish workflow needs to know about one crate beyond the release command's own arguments: the system packages
 it compiles against, how its `.crate` is uploaded, and which archives its GitHub release holds. One entry of
 the registry file carries all of it, so adding a crate is adding one entry.

 Every default is what the newest crates do, so a new entry states only where its crate differs. The fields and the entry
 to copy are listed in this package's `README.md`.

 @module
 */

import { usesOnly, } from '@monochromatic-dev/shell-argument-core/ts/character-set.ts';

import {
  registryFileName,
  slugCharacters,
  systemPackageCharacters,
} from './constants.ts';
import {
  type GithubReleaseSettings,
  parseGithubRelease,
} from './crate-github-release-settings.ts';
import {
  type Fields,
  flag,
  line,
  names,
  refused,
  slug,
} from './registry-field-readers.ts';
import { parseCrateName, } from './validate.ts';

export type {
  GithubReleaseSettings,
  ReleaseBuild,
  SmokeKind,
} from './crate-github-release-settings.ts';

/**
 What the publish workflow does with one crate.
 */
export type PublishSettings = {
  /**
   Ubuntu packages installed before the crate is compiled.
   */
  readonly systemPackages: readonly string[];
  /**
   Name under which the publish job keeps cargo's build folder in the Actions cache; empty for no cache.
   */
  readonly publishCache: string;
  /**
   Whether `cargo package` and `cargo publish` get `--locked`.
   */
  readonly lockedPublish: boolean;
  /**
   Crates whose required version the publish job waits to see in the crates.io index.
   */
  readonly publishWaitsFor: readonly string[];
  /**
   Whether the crate is neither uploaded nor released in a run that could not compute the state of a crate it builds on.
   Every other crate goes on: `cargo package` refuses on its own what crates.io lacks.
   */
  readonly heldWhenADependencyStateFails: boolean;
  /**
   Why the publish workflow runs no test of this crate before it is uploaded or released, empty for every crate whose
   tests it runs. Only a crate without a `test` target may say so, and each step that publishes it repeats the reason.
   */
  readonly notTestedBecause: string;
  /**
   Whether an alpha of this crate waits for its tests in the publish run, as every other version does. Every other
   crate's alpha waits for no extra work (the owner's standing rule of 2026-11-11).
   */
  readonly alphasNeedTests: boolean;
  /**
   Whether this crate's release tests take the Namespace machine with the kept build cache instead of GitHub's
   machine. A release counts as a run somebody waits for, and the twelve minutes count over the entire run.
   */
  readonly testsOnNamespaceMachine: boolean;
  /**
   Whether the older versions on crates.io stay on offer once a newer one is out. The wait commands yank them otherwise
   (the owner on 2026-11-04 and 2026-12-25, `doc/planning/crate-release-yank-after-publish.md`).
   */
  readonly keepsOlderVersions: boolean;
  /**
   The GitHub release, absent for a crate that has none.
   */
  readonly githubRelease?: GithubReleaseSettings;
};

/**
 Names of the publishing fields an entry may hold, which the registry parser accepts beside its own.
 */
export const publishSettingKeys: readonly string[] = [
  'systemPackages',
  'publishCache',
  'lockedPublish',
  'publishWaitsFor',
  'heldWhenADependencyStateFails',
  'notTestedBecause',
  'alphasNeedTests',
  'testsOnNamespaceMachine',
  'keepsOlderVersions',
  'githubRelease',
];

/**
 Read the publishing fields of one registry entry.

 @param entry - the entry's fields, whose unknown keys the registry parser has refused

 @param label - where the entry sits, for messages

 @returns the validated settings with every default filled in

 @throws CrateReleaseError naming the crate and the field when anything is unknown or unsafe

 @example
 ```ts
 parsePublishSettings({ entry: {}, label: 'crate "a"' });
 ```
 */
export function parsePublishSettings({
  entry,
  label,
}: {
  readonly entry: Readonly<Record<string, unknown>>;
  readonly label: string;
}): PublishSettings {
  /**
   The entry and its label, which every reader takes.
   */
  const at: Fields = {
    fields: entry,
    label,
  };
  /**
   The release as the entry wrote it, absent for a crate without one.
   */
  const written = entry.githubRelease;
  return {
    systemPackages: names({
      ...at,
      key: 'systemPackages',
      parse: function parseSystemPackage(value: string): string {
        if (!usesOnly({
          text: value,
          allowed: systemPackageCharacters,
        }))
          throw refused({
            label: `${label} "systemPackages"`,
            expectation: 'Ubuntu package names',
            value,
          });
        return value;
      },
    }),
    publishCache: slug({
      ...at,
      key: 'publishCache',
      allowed: slugCharacters,
    }),
    lockedPublish: flag({
      ...at,
      key: 'lockedPublish',
      fallback: false,
    }),
    publishWaitsFor: names({
      ...at,
      key: 'publishWaitsFor',
      parse: function parseAwaited(value: string): string {
        return parseCrateName({
          option: `${registryFileName} ${label} "publishWaitsFor"`,
          value,
        });
      },
    }),
    heldWhenADependencyStateFails: flag({
      ...at,
      key: 'heldWhenADependencyStateFails',
      fallback: false,
    }),
    notTestedBecause: line({
      ...at,
      key: 'notTestedBecause',
    }),
    alphasNeedTests: flag({
      ...at,
      key: 'alphasNeedTests',
      fallback: false,
    }),
    testsOnNamespaceMachine: flag({
      ...at,
      key: 'testsOnNamespaceMachine',
      fallback: false,
    }),
    keepsOlderVersions: flag({
      ...at,
      key: 'keepsOlderVersions',
      fallback: false,
    }),
    ...(written === undefined ? {} : {
      githubRelease: parseGithubRelease({
        value: written,
        label,
      }),
    }),
  };
}

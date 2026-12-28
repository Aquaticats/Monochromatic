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
  releaseTargets,
  registryFileName,
  runnerLabelCharacters,
  slugCharacters,
  smokeKinds,
  systemPackageCharacters,
} from './constants.ts';
import { isRecord, } from './json-value.ts';
import {
  type Fields,
  flag,
  line,
  names,
  refused,
  refuseUnknownFields,
  slug,
} from './registry-field-readers.ts';
import { parseCrateName, } from './validate.ts';

/**
 How a built binary proves that it starts and is the release it was built as.
 */
export type SmokeKind = typeof smokeKinds[number];

/**
 One archive of a release: the Rust target it is built for and the GitHub runner that builds it.
 */
export type ReleaseBuild = {
  readonly target: string;
  readonly runner: string;
};

/**
 What the GitHub release of a crate holds and says.
 */
export type GithubReleaseSettings = {
  /**
   The archives of its binaries, in the order the workflow builds them; empty for a library.
   */
  readonly builds: readonly ReleaseBuild[];
  /**
   Whether the release holds the crate's source package, which is how a project outside this repository takes a library.
   */
  readonly sourcePackage: boolean;
  /**
   Sentence of the release notes that names the platforms; empty for none.
   */
  readonly platforms: string;
  /**
   First word of the release title; empty for the binary's name.
   */
  readonly title: string;
  /**
   Start of the release notes, where `{version}` stands for the version; empty for `<crate> v{version}`.
   */
  readonly notesSubject: string;
  /**
   Whether a version whose tag exists builds and releases nothing, because a release here cannot be replaced.
   */
  readonly skipWhenTagExists: boolean;
  /**
   Whether the release is made only after this crate's own publish job passed.
   */
  readonly waitsForPublish: boolean;
  /**
   Whether the checksums file lists every archive in one name order, rather than the `.tar.gz` ones before the `.zip` ones.
   */
  readonly checksumsByName: boolean;
  /**
   How the built and the extracted binary are checked.
   */
  readonly smoke: SmokeKind;
  /**
   Whether each archive holds the crate's `LICENSES` files.
   */
  readonly licenses: boolean;
  /**
   Whether a crate without a `README.md` still releases.
   */
  readonly readmeOptional: boolean;
  /**
   Whether the binary is built with `--locked`.
   */
  readonly lockedBuild: boolean;
  /**
   Whether the musl legs name `musl-gcc` to the crates that compile C.
   */
  readonly muslCompiler: boolean;
  /**
   Whether a musl binary must be proven statically linked before it is packaged.
   */
  readonly checksStaticMusl: boolean;
  /**
   Whether a Windows binary must be proven to import no Visual C++ runtime.
   */
  readonly checksNoVisualCppRuntime: boolean;
  /**
   Name of the speed check job that must pass before the release; empty for none.
   */
  readonly speedCheck: string;
};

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
  'keepsOlderVersions',
  'githubRelease',
];

/**
 Names of the fields a `githubRelease` object may hold.
 */
const releaseKeys: readonly string[] = [
  'builds',
  'sourcePackage',
  'platforms',
  'title',
  'notesSubject',
  'skipWhenTagExists',
  'waitsForPublish',
  'checksumsByName',
  'smoke',
  'licenses',
  'readmeOptional',
  'lockedBuild',
  'muslCompiler',
  'checksStaticMusl',
  'checksNoVisualCppRuntime',
  'speedCheck',
];

/**
 Read the archives of a release: each Rust target with the runner that builds it.

 @param fields - the `githubRelease` fields and label

 @returns the builds in the order written

 @throws CrateReleaseError when there is none, a target is not one this repository releases, or a runner is no label

 @example
 ```ts
 builds({ fields: { builds: { 'x86_64-unknown-linux-gnu': 'ubuntu-24.04' } }, label: 'crate "a"' });
 ```
 */
function builds({
  fields,
  label,
}: Fields): readonly ReleaseBuild[] {
  /**
   The field as written.
   */
  const value = fields.builds;
  if ((!isRecord(value)) || (Object.keys(value)
    .length
    === 0))
    throw refused({
      label: `${label} "builds"`,
      expectation: 'an object of target and runner pairs, which only a release with "sourcePackage" may leave out',
      value,
    });
  return Object.entries(value)
    .map(function parseBuild([target, runner]): ReleaseBuild {
      if (!releaseTargets.includes(target))
        throw refused({
          label: `${label} "builds"`,
          expectation: `targets of ${JSON.stringify(releaseTargets)}, and no Intel Mac (AGENTS.md rule IMB)`,
          value: target,
        });
      if (((typeof runner) !== 'string') || (!usesOnly({
        text: runner as string,
        allowed: runnerLabelCharacters,
      })))
        throw refused({
          label: `${label} "builds" ${JSON.stringify(target)}`,
          expectation: 'a runner label such as "ubuntu-24.04"',
          value: runner,
        });
      return {
        target,
        runner: runner as string,
      };
    });
}

/**
 Read the smoke check of a release.

 @param fields - the `githubRelease` fields and label

 @returns the kind, `version-line` when the field is absent

 @throws CrateReleaseError when the field names no known check

 @example
 ```ts
 smoke({ fields: {}, label: 'crate "a"' });
 ```
 */
function smoke({
  fields,
  label,
}: Fields): SmokeKind {
  /**
   The field as written.
   */
  const value = fields.smoke ?? smokeKinds[0];
  /**
   The known kind of that name, when there is one.
   */
  const found = smokeKinds.find(function isNamed(kind) {
    return kind === value;
  });
  if (found === undefined)
    throw refused({
      label: `${label} "smoke"`,
      expectation: `one of ${JSON.stringify(smokeKinds)}`,
      value,
    });
  return found;
}

/**
 Read the GitHub release of a crate. It holds the archives of its binaries, the crate's source package, or both; one that
 names neither would be an empty release and is refused.

 @param value - the `githubRelease` field, which the caller has found present

 @param label - where the entry sits

 @returns the validated settings with every default filled in

 @throws CrateReleaseError naming the crate and the field when anything is missing, unknown or unsafe

 @example
 ```ts
 parseGithubRelease({ value: { builds: { 'x86_64-unknown-linux-gnu': 'ubuntu-24.04' } }, label: 'crate "a"' });
 ```
 */
function parseGithubRelease({
  value,
  label,
}: {
  readonly value: unknown;
  readonly label: string;
}): GithubReleaseSettings {
  /**
   Where the object sits, for messages.
   */
  const releaseLabel = `${label} "githubRelease"`;
  if (!isRecord(value))
    throw refused({
      label: releaseLabel,
      expectation: 'an object',
      value,
    });
  /**
   The object and its label, which every reader takes.
   */
  const at: Fields = {
    fields: value,
    label: releaseLabel,
  };
  refuseUnknownFields({
    ...at,
    allowed: releaseKeys,
  });
  /**
   Whether the release holds the source package.
   */
  const sourcePackage = flag({
    ...at,
    key: 'sourcePackage',
    fallback: false,
  });
  return {
    builds: sourcePackage && (value.builds === undefined) ? [] : builds(at),
    sourcePackage,
    platforms: line({
      ...at,
      key: 'platforms',
    }),
    title: line({
      ...at,
      key: 'title',
    }),
    notesSubject: line({
      ...at,
      key: 'notesSubject',
    }),
    skipWhenTagExists: flag({
      ...at,
      key: 'skipWhenTagExists',
      fallback: true,
    }),
    waitsForPublish: flag({
      ...at,
      key: 'waitsForPublish',
      fallback: true,
    }),
    checksumsByName: flag({
      ...at,
      key: 'checksumsByName',
      fallback: false,
    }),
    smoke: smoke(at),
    licenses: flag({
      ...at,
      key: 'licenses',
      fallback: true,
    }),
    readmeOptional: flag({
      ...at,
      key: 'readmeOptional',
      fallback: false,
    }),
    lockedBuild: flag({
      ...at,
      key: 'lockedBuild',
      fallback: true,
    }),
    muslCompiler: flag({
      ...at,
      key: 'muslCompiler',
      fallback: true,
    }),
    checksStaticMusl: flag({
      ...at,
      key: 'checksStaticMusl',
      fallback: true,
    }),
    checksNoVisualCppRuntime: flag({
      ...at,
      key: 'checksNoVisualCppRuntime',
      fallback: false,
    }),
    speedCheck: slug({
      ...at,
      key: 'speedCheck',
      allowed: slugCharacters,
    }),
  };
}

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

/**
 The GitHub release fields of one registry entry: the archives a release holds, how each built binary is checked, and
 the defaults the publish workflow fills in. `crate-publish-settings.ts` reads the rest of the entry and imports these
 settings.

 @module
 */

import { usesOnly, } from '@monochromatic-dev/shell-argument-core/ts/character-set.ts';

import {
  releaseTargets,
  runnerLabelCharacters,
  slugCharacters,
  smokeKinds,
} from './constants.ts';
import { isRecord, } from './json-value.ts';
import {
  type Fields,
  flag,
  line,
  refused,
  refuseUnknownFields,
  slug,
} from './registry-field-readers.ts';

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
export function parseGithubRelease({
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

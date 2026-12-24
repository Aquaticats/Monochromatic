/**
 What the publish workflow needs to know about one crate beyond the release command's own arguments: the system packages
 it compiles against, how its `.crate` is uploaded, and which binary archives its GitHub release holds. One entry of
 the registry file carries all of it, so adding a crate is adding one entry.

 Every default is what the newest crates do, so a new entry states only where its crate differs. The fields and the entry
 to copy are listed in this package's `README.md`.

 @module
 */

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';
import { usesOnly, } from '@monochromatic-dev/shell-argument-core/ts/character-set.ts';

import {
  releaseTargets,
  registryFileName,
  runnerLabelCharacters,
  slugCharacters,
  smokeKinds,
  systemPackageCharacters,
} from './constants.ts';
import { CrateReleaseError, } from './error.ts';
import {
  hasControlCharacter,
  parseCrateName,
} from './validate.ts';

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
 What the GitHub release of a crate that ships a binary holds and says.
 */
export type GithubReleaseSettings = {
  /**
   The archives, in the order the workflow builds them.
   */
  readonly builds: readonly ReleaseBuild[];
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
   The GitHub release, present for a crate that ships a binary.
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
  'githubRelease',
];

/**
 Names of the fields a `githubRelease` object may hold.
 */
const releaseKeys: readonly string[] = [
  'builds',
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
 The fields of an object of the registry file and where it sits, for messages.
 */
type Fields = {
  readonly fields: Readonly<Record<string, unknown>>;
  readonly label: string;
};

/**
 Refuse a value of the registry file.

 @param label - where the value sits

 @param expectation - what a valid value is

 @param value - the refused value

 @returns the error to throw

 @example
 ```ts
 refused({ label: 'crate "a" "title"', expectation: 'text', value: 1 });
 ```
 */
function refused({
  label,
  expectation,
  value,
}: {
  readonly label: string;
  readonly expectation: string;
  readonly value: unknown;
}): CrateReleaseError {
  return new CrateReleaseError(`${registryFileName}: ${label} needs ${expectation}; got ${JSON.stringify(value)}.`);
}

/**
 Read an optional switch.

 @param fields - the object's fields and label

 @param key - field name

 @param fallback - value of an absent field

 @returns the switch

 @throws CrateReleaseError when the field holds anything else

 @example
 ```ts
 flag({ fields: {}, label: 'crate "a"', key: 'licenses', fallback: true });
 ```
 */
function flag({
  fields,
  label,
  key,
  fallback,
}: Fields & {
  readonly key: string;
  readonly fallback: boolean;
}): boolean {
  /**
   The field as written.
   */
  const value = fields[key];
  if (value === undefined)
    return fallback;
  if ((typeof value) !== 'boolean')
    throw refused({
      label: `${label} "${key}"`,
      expectation: 'true or false',
      value,
    });
  return value as boolean;
}

/**
 Read an optional line of text, which reaches a release title or its notes.

 @param fields - the object's fields and label

 @param key - field name

 @returns the text, empty when the field is absent

 @throws CrateReleaseError when the field is not one line of text

 @example
 ```ts
 line({ fields: { title: 'a' }, label: 'crate "a"', key: 'title' });
 ```
 */
function line({
  fields,
  label,
  key,
}: Fields & { readonly key: string; }): string {
  /**
   The field as written.
   */
  const value = fields[key];
  if (value === undefined)
    return '';
  if (((typeof value) !== 'string') || hasControlCharacter(value as string))
    throw refused({
      label: `${label} "${key}"`,
      expectation: 'one line of text',
      value,
    });
  return value as string;
}

/**
 Read an optional name made of the given characters.

 @param fields - the object's fields and label

 @param key - field name

 @param allowed - characters the name may hold

 @returns the name, empty when the field is absent

 @throws CrateReleaseError when the field is not such a name

 @example
 ```ts
 slug({ fields: { publishCache: 'fs' }, label: 'crate "a"', key: 'publishCache', allowed: slugCharacters });
 ```
 */
function slug({
  fields,
  label,
  key,
  allowed,
}: Fields & {
  readonly key: string;
  readonly allowed: string;
}): string {
  /**
   The field as written.
   */
  const value = line({
    fields,
    label,
    key,
  });
  if ((value !== '') && (!usesOnly({
    text: value,
    allowed,
  })))
    throw refused({
      label: `${label} "${key}"`,
      expectation: 'a plain name',
      value,
    });
  return value;
}

/**
 Read an optional list of names.

 @param fields - the object's fields and label

 @param key - field name

 @param parse - checks one name, throwing for an unsafe one

 @returns the names, empty when the field is absent

 @throws CrateReleaseError when the field is not a list of text or a name is refused

 @example
 ```ts
 names({ fields: {}, label: 'crate "a"', key: 'publishWaitsFor', parse: (value) => value });
 ```
 */
function names({
  fields,
  label,
  key,
  parse,
}: Fields & {
  readonly key: string;
  readonly parse: (value: string) => string;
}): readonly string[] {
  /**
   The field as written.
   */
  const value = fields[key];
  if (value === undefined)
    return [];
  if (!Array.isArray(value))
    throw refused({
      label: `${label} "${key}"`,
      expectation: 'a list of names',
      value,
    });
  return (value as readonly unknown[]).map(function parseName(item): string {
    if ((typeof item) !== 'string')
      throw refused({
        label: `${label} "${key}"`,
        expectation: 'a list of names',
        value,
      });
    return parse(item as string);
  });
}

/**
 Refuse an object that holds a field no reader uses.

 @param fields - the object's fields and label

 @param allowed - the fields it may hold

 @throws CrateReleaseError naming the unknown fields and the known ones

 @example
 ```ts
 refuseUnknownFields({ fields: {}, label: 'crate "a"', allowed: [] });
 ```
 */
function refuseUnknownFields({
  fields,
  label,
  allowed,
}: Fields & { readonly allowed: readonly string[]; }): void {
  /**
   Fields the object holds that no reader uses.
   */
  const unknown = Object.keys(fields)
    .filter(function isUnknown(key) {
      return !allowed.includes(key);
    });
  if (unknown.length > 0)
    throw new CrateReleaseError(
      `${registryFileName}: ${label} has unknown fields ${JSON.stringify(unknown)}; the fields are ${JSON.stringify(allowed)}.`,
    );
}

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
      expectation: 'an object of target and runner pairs',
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
 Read the GitHub release of a crate that ships a binary.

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
  return {
    builds: builds(at),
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
   The release as the entry wrote it, absent for a library.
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
    ...(written === undefined ? {} : {
      githubRelease: parseGithubRelease({
        value: written,
        label,
      }),
    }),
  };
}

import { resolve } from 'node:path';

import type { GithubReleaseSettings } from './crate-publish-settings.ts';
import type {
  CrateRegistry,
  RegistryEntry,
} from './crate-registry.ts';
import {
  defaultAssetTemplates,
  defaultAttempts,
  defaultCurlMaxTimeSeconds,
  defaultFollowAttempts,
  defaultPollIntervalSeconds,
  defaultRunListLimit,
  defaultTagTemplate,
  defaultUserAgent,
  defaultWorkflow,
  sourcePackageAssetTemplate,
  versionPlaceholder,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import {
  type OlderVersionsRule,
  olderVersionsRuleOf,
} from './older-versions-on-crates-io.ts';
import {
  optionValue,
  type RawArguments,
  repeatedValues,
  requiredValue,
  rootOf,
  splitArguments,
  valueOr,
} from './option-parsing.ts';
import { readRepositoryReleaseFiles } from './repository-release-files.ts';
import {
  parseCrateName,
  parseRepository,
  parseSha,
  parseTemplate,
  parseUserAgent,
  parseWholeNumber,
  parseWorkflowName,
} from './validate.ts';
import { assertReleaseVersion } from './version.ts';

/**
 The settings that shape how the publish workflow is found and its result is checked, shared by every command that
 waits for a publish.
 */
export type PublishCheckSettings = {
  /**
   Workflow file that publishes.
   */
  readonly workflow: string;
  /**
   `owner/name` passed to `gh`; absent to let `gh` read the repository from the working directory.
   */
  readonly repo?: string;
  /**
   Looks for the run before giving up.
   */
  readonly attempts: number;
  /**
   Seconds between two looks.
   */
  readonly pollIntervalSeconds: number;
  /**
   Looks used to follow one run to its own end before the wait gives up.
   */
  readonly followAttempts: number;
  /**
   Recent runs listed on each look.
   */
  readonly runLimit: number;
  /**
   Template of the release tag.
   */
  readonly tagTemplate: string;
  /**
   Templates of the asset names the release must hold.
   */
  readonly assetTemplates: readonly string[];
  /**
   `User-Agent` sent to crates.io.
   */
  readonly userAgent: string;
  /**
   Seconds before `curl` gives up.
   */
  readonly maxTimeSeconds: number;
  /**
   Whether the crate has a GitHub release, as its registry entry says. The check leaves the release assets out of a crate
   without one.
   */
  readonly shipsReleaseArchives: boolean;
  /**
   True when the crate's registry entry names release checks, which a rehearsal waits for and names.
   */
  readonly expectsReleaseChecks?: boolean;
};

/**
 Everything the publish check needs, validated.
 */
export type WaitOptions = PublishCheckSettings & {
  /**
   Absolute path of the repository root, where `gh` runs so it finds the repository.
   */
  readonly root: string;
  /**
   Name of the crate, as on crates.io.
   */
  readonly crateName: string;
  /**
   Lower-case commit hash or prefix whose workflow run is awaited.
   */
  readonly sha: string;
  /**
   Version expected on crates.io and in the release.
   */
  readonly version: string;
  /**
   What becomes of the crate's older versions on crates.io once this one is out.
   */
  readonly olderVersions: OlderVersionsRule;
};

/**
 Option definitions of the publish check settings in the `node:util` `parseArgs` format, which every command that waits
 for a publish accepts.
 */
export const publishCheckOptionDefinitions = {
  'workflow': { type: 'string' },
  'repo': { type: 'string' },
  'attempts': { type: 'string' },
  'poll-interval': { type: 'string' },
  'follow-attempts': { type: 'string' },
  'run-limit': { type: 'string' },
  'tag-template': { type: 'string' },
  'asset-template': {
    type: 'string',
    multiple: true
  },
  'user-agent': { type: 'string' },
  'max-time': { type: 'string' },
} as const;

/**
 Option definitions of the wait command in the `node:util` `parseArgs` format.
 */
const waitOptionDefinitions = {
  'root': { type: 'string' },
  'crate-name': { type: 'string' },
  ...publishCheckOptionDefinitions,
} as const;

/**
 Read a whole-number option, or its default when absent.

 @param raw - split command line

 @param name - long option name without the hyphens

 @param fallback - default, checked like a given value

 @returns the number

 @example
 ```ts
 numberOption({ raw, name: 'attempts', fallback: 45 });
 ```
 */
function numberOption({
  raw,
  name,
  fallback,
}: {
  readonly raw: RawArguments;
  readonly name: string;
  readonly fallback: number;
}): number {
  return parseWholeNumber({
    option: `--${name}`,
    value: valueOr({
      raw,
      name,
      fallback: String(fallback)
    })
  });
}

/**
 The assets a crate's release is expected to hold when the command line names none.

 @param release - what the registry says of the release, absent for a crate it does not list

 @returns the templates: the default binary archives, the source package, or both

 @example
 ```ts
 expectedAssetTemplates(entry.publishSettings.githubRelease);
 ```
 */
function expectedAssetTemplates(release?: GithubReleaseSettings): readonly string[] {
  if (release === undefined)
    return defaultAssetTemplates;
  return [
    ...(release.builds
      .length
      === 0 ? [] : defaultAssetTemplates),
    ...(release.sourcePackage ? [sourcePackageAssetTemplate] : []),
  ];
}

/**
 Read and validate the publish check settings of a command line.

 @param raw - split command line, whose options include `publishCheckOptionDefinitions`

 @param entry - the crate's registry entry, absent for a crate the registry does not list, which is then expected to have
 a GitHub release with binary archives

 @returns the validated settings, with defaults for what is absent

 @throws CrateReleaseError naming the option and the valid form when a value is malformed or unsafe

 @example
 ```ts
 parsePublishCheckSettings({ raw: splitArguments({ argv: [], options: publishCheckOptionDefinitions }), entry });
 ```
 */
export function parsePublishCheckSettings({
  raw,
  entry,
}: {
  readonly raw: RawArguments;
  readonly entry?: RegistryEntry;
}): PublishCheckSettings {
  /**
   What the registry says of the crate's GitHub release.
   */
  const release = entry?.publishSettings
    .githubRelease;
  /**
   Repository, when one was named.
   */
  const repo = optionValue({
    raw,
    name: 'repo'
  });
  /**
   Asset templates as given; the defaults apply when none is given.
   */
  const assetTemplates = repeatedValues({
    raw,
    name: 'asset-template'
  });
  /**
   The crate's release checks, when its registry entry names them.
   */
  const releaseChecks = entry?.releaseChecks;
  /**
   True when the crate has release checks a rehearsal waits for and names.
   */
  const expectsReleaseChecks = (releaseChecks !== undefined) && (releaseChecks.length > 0);
  return {
    workflow: parseWorkflowName({
      option: '--workflow',
      value: valueOr({
        raw,
        name: 'workflow',
        fallback: defaultWorkflow
      })
    }),
    ...(repo.found ? {
      repo: parseRepository({
        option: '--repo',
        value: repo.value
      })
    } : {}),
    attempts: numberOption({
      raw,
      name: 'attempts',
      fallback: defaultAttempts
    }),
    pollIntervalSeconds: numberOption({
      raw,
      name: 'poll-interval',
      fallback: defaultPollIntervalSeconds
    }),
    followAttempts: numberOption({
      raw,
      name: 'follow-attempts',
      fallback: defaultFollowAttempts
    }),
    runLimit: numberOption({
      raw,
      name: 'run-limit',
      fallback: defaultRunListLimit
    }),
    tagTemplate: parseTemplate({
      option: '--tag-template',
      value: valueOr({
        raw,
        name: 'tag-template',
        fallback: defaultTagTemplate
      }),
      required: [versionPlaceholder],
    }),
    assetTemplates: (assetTemplates.length === 0 ? expectedAssetTemplates(release) : assetTemplates)
      .map(function parseAssetTemplate(value) {
        return parseTemplate({
          option: '--asset-template',
          value,
          required: [versionPlaceholder]
        });
      }),
    userAgent: parseUserAgent({
      option: '--user-agent',
      value: valueOr({
        raw,
        name: 'user-agent',
        fallback: defaultUserAgent
      })
    }),
    maxTimeSeconds: numberOption({
      raw,
      name: 'max-time',
      fallback: defaultCurlMaxTimeSeconds
    }),
    shipsReleaseArchives: (entry === undefined) || (release !== undefined),
    ...(expectsReleaseChecks ? { expectsReleaseChecks: true } : {}),
  };
}

/**
 Read and validate the command line of the wait command.

 @param argv - arguments after the script path: options, then `<sha> <version>`

 @param root - repository root used when `--root` is absent, or a function that finds it only when needed

 @param registry - the registry of releasable crates, when known: the wait checks no release assets of a crate whose entry
 names no GitHub release; an unlisted crate keeps the check

 @returns the validated options

 @throws CrateReleaseError naming the argument and the valid form when anything is missing, malformed or unsafe

 @example
 ```ts
 parseWaitArguments({ argv: ['--crate-name', 'c', 'abcdef0', '1.0.0'], root: '/r' });
 ```
 */
export async function parseWaitArguments({
  argv,
  root,
  registry,
}: {
  readonly argv: readonly string[];
  readonly root: string | (() => string);
  readonly registry?: () => CrateRegistry;
}): Promise<WaitOptions> {
  /**
   Options and positionals, split but not yet validated.
   */
  const raw = splitArguments({
    argv,
    options: waitOptionDefinitions
  });
  /**
   The two positional arguments and anything beyond them.
   */
  const [sha, version, ...extra] = raw.positionals;
  if ((sha === undefined) || (version === undefined)
    || (extra.length > 0))
    throw new CrateReleaseError(
      `Expected exactly two arguments <sha> <version> after the options, got ${String(raw.positionals
        .length)}.`,
    );
  /**
   The crate, checked as a name.
   */
  const crateName = parseCrateName({
    option: '--crate-name',
    value: requiredValue({
      raw,
      name: 'crate-name'
    })
  });
  /**
   The registry, absent when none was given.
   */
  const known = registry?.();
  /**
   The registry entry, absent when no registry was given or the crate is not listed.
   */
  const entry = known?.get(crateName);
  /**
   Absolute path of the repository root.
   */
  const rootPath = resolve(rootOf({
    raw,
    root
  }));
  /**
   The repository snapshot whose pin files name the dependents, when a registry is known.
   */
  const repositoryFiles = known === undefined ? undefined : await readRepositoryReleaseFiles({ root: rootPath });
  return {
    root: rootPath,
    crateName,
    sha: parseSha({
      option: '<sha>',
      value: sha
    }),
    version: assertReleaseVersion({
      option: '<version>',
      value: version
    }),
    ...parsePublishCheckSettings({
      raw,
      ...(entry === undefined ? {} : { entry }),
    }),
    olderVersions: olderVersionsRuleOf({
      ...(known === undefined ? {} : { registry: known }),
      crateName,
      ...(repositoryFiles === undefined ? {} : { repositoryFiles }),
    }),
  };
}

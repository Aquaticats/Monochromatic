/**
 `publish:fastly`: publish `dist/` to the Fastly KV Store as the build's own
 collection, promote it to `live`, then delete the collections that expired.

 The three steps run one after another inside this one program, which is what
 the publisher's own help asks for: `clean` "can delete files that a publish
 uses before the publish writes its index", so it must never run beside a
 publish, and the workflow's one `site-publish` concurrency group keeps one
 publish at a time (`../../VETTING.fastly-static-publisher-2026-12-03.md`,
 condition 4).

 The app is its own npm project inside this package (`fastly-serve/`), so the
 publisher's CLI is that project's dependency and every call takes
 `--project-dir=fastly-serve`, which is what makes its `rootDir` of `../dist`
 this package's build. The token travels in `FASTLY_API_TOKEN` and never as
 `--fastly-api-token`, which would put it in `ps` (VETTING, condition 6).

 Run through
`pants --no-pantsd run //package/ssg/aquati.cat:publish.fastly -- --build <id> [--service <id>] [--local]`.
 */

import {
  join,
  resolve,
} from 'node:path';

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import spawn from 'nano-spawn';

import { readSiteBuildManifest, } from '../src/build/site-build-manifest-read.ts';
import type { SiteBuildManifest, } from '../src/build/publish-manifest.ts';
import { SITE_BUILD_MANIFEST_FILE, } from '../src/build/site-build-walk.ts';

import {
  optionValues,
  parseOptions,
  requireOption,
  switchGiven,
} from './options.ts';
import {
  environmentWithStoredValues,
} from './task-environment.ts';

//region Names

/**
 The Compute app, whose `package.json` carries the publisher as a dependency.
 */
const APP_DIRECTORY = 'fastly-serve';

/**
 The publisher's own CLI, installed by that app.

 Relative to the package directory, where {@link runStep} starts it.
 */
const CLI = join(
  APP_DIRECTORY,
  'node_modules',
  '.bin',
  'compute-js-static-publish',
);

/**
 What a collection that is not `live` lives for: the rollback window after a
 publish.

 Every build is also in the builds repository for ever, so a rollback from after
 this needs a republish rather than a promotion
 (`../../DESIGN.site-update-of-2026-12.md`, Part 3, "Rollback, name by name").
 */
const COLLECTION_LIFETIME = '30d';

/**
 The collection visitors are served from.
 */
const LIVE_COLLECTION = 'live';

/**
 How many digits the year field of a build id holds.
 */
const BUILD_YEAR_DIGITS = 4;

/**
 How many digits the month field of a build id holds.
 */
const BUILD_MONTH_DIGITS = 2;

/**
 How many digits the day field of a build id holds.
 */
const BUILD_DAY_DIGITS = 2;

/**
 How many digits a build id's clock field holds: hours, minutes and seconds
 written together.
 */
const BUILD_TIME_DIGITS = 6;

/**
 How many digits a build id's commit field holds, which is how many hex digits
 the stamp step of the workflow's `build` job keeps.
 */
const BUILD_COMMIT_DIGITS = 12;

/**
 The digits a decimal field of a build id is written with.
 */
const DECIMAL_DIGITS = '0123456789';

/**
 The digits a commit field of a build id is written with.
 */
const HEX_DIGITS = '0123456789abcdef';

/**
 The dot between a build id's date fields.
 */
const BUILD_ID_DATE_SEPARATOR = '.';

/**
 The hyphen before a build id's commit field.
 */
const BUILD_ID_COMMIT_SEPARATOR = '-';

/**
 The package directory, which every default path is resolved against.
 */
const PACKAGE_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 The options this task accepts.
 */
const FASTLY_OPTIONS: ReadonlyMap<string, 'value' | 'switch'> = new Map([
  [
    '--build',
    'value',
  ],
  [
    '--service',
    'value',
  ],
  [
    '--local',
    'switch',
  ],
],);

/**
 Whether one field of a build id is written with the characters it may hold.

 @param value - the field, as the command line spelled it

 @param allowed - the characters that field may hold

 @returns true when the field is not empty and holds nothing else
 */
function isFieldOf({
  value,
  allowed,
}: {
  readonly value: string;
  readonly allowed: string;
},): boolean {
  if (value === '') return false;
  for (const character of value) {
    if (!allowed.includes(character,)) return false;
  }
  return true;
}

/**
 The lengths a build id's fields take, in the order they stand.
 */
const BUILD_FIELD_DIGITS = [
  BUILD_YEAR_DIGITS,
  BUILD_MONTH_DIGITS,
  BUILD_DAY_DIGITS,
  BUILD_TIME_DIGITS,
  BUILD_COMMIT_DIGITS,
] as const;

/**
 The separator that follows one field of a build id: a dot after each date field, and the hyphen before the
 commit. The last field, the commit, is followed by nothing, and no caller asks about it.

 @param index - position of the field among {@link BUILD_FIELD_DIGITS}

 @returns the separator written after that field
 */
function separatorAfterField(index: number,): string {
  return index < (BUILD_FIELD_DIGITS.length - 2)
    ? BUILD_ID_DATE_SEPARATOR
    : BUILD_ID_COMMIT_SEPARATOR;
}

/**
 Whether a word is the build id the workflow's `build` job stamps: the year,
 the month and the day in digits, the clock in digits, then the commit's own hex
 digits, with a dot between the date fields and a hyphen before the commit.

 The workflow builds the same word from one clock (`.github/workflows/site-publish.yml`,
 the `build` job's `stamp` step), and this task reads it to name the
 collection, which is why the shape is checked here rather than trusted.

 @param value - the word the command line gave

 @returns true when the word has that shape
 */
function isStampedBuild({
  value,
}: {
  readonly value: string;
},): boolean {
  /**
   Where each field starts, and where the word ends after the last one: every earlier field and the separator
   after each of them come first.
   */
  const fieldStarts = BUILD_FIELD_DIGITS.map(function startOf(
    _digits,
    index,
  ) {
    return BUILD_FIELD_DIGITS.slice(
      0,
      index,
    )
      .reduce(
      function addEarlierField(
        sum: number,
        earlier,
        earlierIndex,
      ) {
        return sum
          + earlier
          + separatorAfterField(earlierIndex,)
            .length;
      },
      0,
      );
  },);
  /**
   How long a word of that shape is: where the commit field starts, plus its digits.
   */
  const totalLength = nonNullishOrThrow(fieldStarts.at(-1,),) + BUILD_COMMIT_DIGITS;
  if (value.length !== totalLength) return false;
  for (const [index, digits,] of BUILD_FIELD_DIGITS.entries()) {
    /**
     Where this field starts.
     */
    const at = nonNullishOrThrow(fieldStarts[index],);
    /**
     The characters this field may hold: digits, and hex digits alone in the
     commit field, which is the last one.
     */
    const allowed = index === (BUILD_FIELD_DIGITS.length - 1) ? HEX_DIGITS : DECIMAL_DIGITS;
    /**
     Whether this field holds only characters it may hold.
     */
    const isField = isFieldOf({
      value: value.slice(
        at,
        at + digits,
      ),
      allowed,
    },);
    if (!isField) return false;
    /**
     Whether this field is followed by a separator, which the last one is not.
     */
    const isLast = index === (BUILD_FIELD_DIGITS.length - 1);
    if (isLast) break;
    if (value[at + digits] !== separatorAfterField(index,)) return false;
  }
  return true;
}

//endregion Names

//region Guards

/**
 Reads one build manifest through the reader every other publish task uses,
 naming the build whose publish needed it.

 @param manifestPath - absolute path of the manifest to read

 @param build - build id the publish is for, named in the failure

 @returns the manifest as the build wrote it

 @throws Error when the manifest cannot be read
 */
async function readManifestFile({
  manifestPath,
  build,
}: {
  readonly manifestPath: string;
  readonly build: string;
},): Promise<SiteBuildManifest> {
  try {
    return await readSiteBuildManifest(
      manifestPath,
    );
  }
  catch (error) {
    throw new Error(
      `publish:fastly could not read ${manifestPath} for build ${build}. Run the manifest task over a build first: pants --no-pantsd run //package/ssg/aquati.cat:publish.manifest -- --build ${build}. Nothing was published.`,
      { cause: error, },
    );
  }
}

/**
 Reads `dist/site-build.json`, naming the build whose publish needed it.

 @param build - build id the publish is for, named in the failure

 @returns the build the tree's manifest names

 @throws Error when the manifest cannot be read, or names another build
 */
async function readManifestBuild({ build }: { readonly build: string; },): Promise<string> {
  /**
   The manifest's path inside the built tree.
   */
  const manifestPath = resolve(
    PACKAGE_ROOT,
    'dist',
    SITE_BUILD_MANIFEST_FILE,
  );
  /**
   The manifest as the build wrote it.
   */
  const manifest = await readManifestFile({
    manifestPath,
    build,
  },);
  if (manifest.build !== build) {
    throw new Error(
      `${manifestPath} names build ${manifest.build} and this run was asked for ${build}. Nothing was published: the mirror would serve a tree that answers another build.`,
    );
  }
  return manifest.build;
}

/**
 Runs one publisher step, whose own output a person reads as it happens.

 It starts in the package directory and not where this task was started: the CLI's path and `--project-dir` are both
 relative to that directory, and the workflow starts every task at the repository root.

 @param arguments_ - the publisher's own words for this step

 @param env - child environment carrying the token when the task environment lacks it

 @throws Error when the CLI cannot be started, or answers nonzero
 */
async function runStep({
  arguments_,
  env,
}: {
  readonly arguments_: readonly string[];
  readonly env: NodeJS.ProcessEnv;
},): Promise<void> {
  /**
   The publisher step this call makes, which every failure below names.
   */
  const [stepName,] = arguments_;
  try {
    await spawn(
      CLI,
      arguments_,
      {
        cwd: PACKAGE_ROOT,
        stdio: 'inherit',
        env,
      },
    );
  }
  catch (error) {
    throw new Error(
      `publish:fastly step '${String(stepName,)}' did not finish: ${String(error,)}. Nothing after it ran, so live still serves the previous collection unless the step that failed was the clean; a step that could not start at all usually means the app's dependencies are missing, which \`pants --no-pantsd export-codegen //package/ssg/aquati.cat:prepare.pnpm\` installs.`,
      { cause: error, },
    );
  }
}

//endregion Guards

//region The three steps

/**
 The parsed command line.
 */
const parsed = parseOptions({
  argv: process.argv
    .slice(2,),
  spec: FASTLY_OPTIONS,
},);

/**
 Child environment holding the token and service from the task environment or
 the encrypted store when the task environment lacks them.
 */
const publishEnvironment = await environmentWithStoredValues({
  keys: [
    'FASTLY_API_TOKEN',
    'FASTLY_SERVICE',
  ],
  env: process.env,
},);

/**
 The build id `dist/site-build.json` carries, which names the new collection.

 Read as required rather than defaulted: a publish of a build id nobody stamped
 would write a collection no check asks for.
 */
const namedBuild = requireOption({
  parsed,
  flag: '--build',
},);

/**
 The same build id, without the spaces a caller may have typed around it.
 */
const build = namedBuild.trim();

/**
 The Fastly service to purge, which `--service` names or the repository variable
 `FASTLY_SERVICE` does.
 */
const [
  namedService,
] = optionValues({
  parsed,
  flag: '--service',
},);

/**
 The repository variable that names the service to purge, when the command line
 names none.
 */
const { FASTLY_SERVICE: declaredService, } = publishEnvironment;

/**
 The repository variable's value, or nothing when it names no service.
 */
const variableService = declaredService ?? '';

/**
 The service name before its surrounding spaces are removed.
 */
const serviceName = namedService ?? variableService;

/**
 The service every call names, or nothing when the store is local.
 */
const service = serviceName.trim();

/**
 Whether this run writes the local simulated store instead of the KV Store.
 */
const local = switchGiven({
  parsed,
  flag: '--local',
},);

if (!isStampedBuild({ value: build, },)) {
  throw new Error(
    `publish:fastly needs --build with the id the build job's stamp step wrote, and '${build}' is not that shape. Nothing was published.`,
  );
}

await readManifestBuild({ build, },);

/**
 The collection this publish writes: the build id with its dots become dashes,
 because a collection name is lowercase a-z, 0-9 and `-`, from 1 to 63
 characters, with no `-` at either end, and the name stays one a person can read
 back in `collections list`.
 */
const collection = build.replaceAll(
  '.',
  '-',
);

/**
 `--local`, when this run rehearses against the simulated store.
 */
const localArguments = local ? ['--local',] : [];

/**
 Whether a service id has to be named: a local store needs none, and neither
 does a run whose repository variable is empty.
 */
const namesService = (!local) && (service !== '');

/**
 The service argument both calls that touch the store carry, or nothing when no
 service is named.
 */
const serviceArguments = namesService ? [`--fastly-service-id=${service}`,] : [];

/**
 Every publisher call this publish makes, in the order it makes them.
 */
const steps: readonly (readonly string[])[] = [
  [
    'publish-content',
    `--project-dir=${APP_DIRECTORY}`,
    `--collection-name=${collection}`,
    `--expires-in=${COLLECTION_LIFETIME}`,
    '--non-interactive',
    ...localArguments,
    ...serviceArguments,
  ],
  [
    'collections',
    'promote',
    `--project-dir=${APP_DIRECTORY}`,
    `--collection-name=${collection}`,
    `--to=${LIVE_COLLECTION}`,
    '--expires-never',
    '--non-interactive',
    ...localArguments,
    ...serviceArguments,
  ],
  // Last, and never beside a publish: it deletes the stored files no kept
  // collection references.
  [
    'clean',
    `--project-dir=${APP_DIRECTORY}`,
    '--delete-expired-collections',
    '--non-interactive',
    ...localArguments,
  ],
];

console.log(`Publishing build ${build} as collection ${collection}${local ? ' (local store)' : ''}`,);

for (const arguments_ of steps) {
  /**
   The publisher step this iteration makes, which is printed before it runs so a
   failure names the step it stopped at.
   */
  const [stepName,] = arguments_;
  console.log(`Running publish:fastly step: ${String(stepName,)}`,);
  // oxlint-disable-next-line no-await-in-loop -- the three steps are one order: promote reads what publish-content wrote, and clean deletes only what promotion left
  await runStep({
    arguments_,
    env: publishEnvironment,
  },);
}

console.log(
  `Fastly serves build ${build} from collection ${LIVE_COLLECTION}; the collection ${collection} is kept for ${COLLECTION_LIFETIME} as the rollback.`,
);

//endregion The three steps

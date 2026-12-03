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
`mise run //package/ssg/aquati.cat:publish:fastly -- --build <id> [--service <id>] [--local]`.
 */

import { spawnSync, } from 'node:child_process';
import {
  existsSync,
  readFileSync,
} from 'node:fs';
import {
  join,
  resolve,
} from 'node:path';

import {
  optionValues,
  parseOptions,
  requireOption,
  switchGiven,
} from './options.ts';

//region Names

/**
 The Compute app, whose `package.json` carries the publisher as a dependency.
 */
const APP_DIRECTORY = 'fastly-serve';

/**
 The publisher's own CLI, installed by that app.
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
 this needs a republish rather than a promotion (`../../DESIGN.site-update-of-2026-12.md`,
 Part 3, "Rollback, name by name").
 */
const COLLECTION_LIFETIME = '30d';

/**
 The collection visitors are served from.
 */
const LIVE_COLLECTION = 'live';

/**
 The build id the workflow's `version` job stamps: date fields, then twelve hex
 digits.
 */
const BUILD_PATTERN = /^[0-9]{4}[.][0-9]{2}[.][0-9]{2}[.][0-9]{6}-[0-9a-f]{12}$/;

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
 The build's manifest, which names the build this publish carries.
 */
type SiteBuildManifest = {
  readonly build: string;
};

//endregion Names

//region Options

/**
 The parsed command line.
 */
const parsed = parseOptions({
  argv: process.argv
    .slice(2,),
  spec: FASTLY_OPTIONS,
},);

/**
 The build id `dist/site-build.json` carries, which names the new collection.

 Read as required rather than defaulted: a publish of a build id nobody stamped
 would write a collection no check asks for.
 */
const build = requireOption({
  parsed,
  flag: '--build',
},).trim();

/**
 The Fastly service to purge, which `--service` names or the repository variable
 `FASTLY_SERVICE` does.
 */
const service = (optionValues({
  parsed,
  flag: '--service',
},)[0] ?? process.env.FASTLY_SERVICE ?? '').trim();

/**
 Whether this run writes the local simulated store instead of the KV Store.
 */
const local = switchGiven({
  parsed,
  flag: '--local',
},);

//endregion Options

//region Guards

/**
 Throws unless the build id has the shape the workflow stamps.

 @throws Error when the id is another shape
 */
function requireStampedBuild(): void {
  if (!BUILD_PATTERN.test(build,)) {
    throw new Error(
      `publish:fastly needs --build with the id the version job stamped, and '${build}' is not that shape. Nothing was published.`,
    );
  }
}

/**
 Reads `dist/site-build.json`, naming the build it was asked for when the tree
 holds none or holds another.

 @returns the tree's manifest

 @throws Error when the tree holds no manifest this publish can read, or one that
   names another build
 */
function readDistManifest(): SiteBuildManifest {
  /**
   The manifest's path inside the built tree.
   */
  const manifestPath = resolve(
    PACKAGE_ROOT,
    'dist',
    'site-build.json',
  );
  if (!existsSync(manifestPath,)) {
    throw new Error(
      `dist/site-build.json is not there, so nothing names what this publish would carry. Run the manifest task over a build first: mise run //package/ssg/aquati.cat:publish:manifest -- --build ${build}. Nothing was published.`,
    );
  }
  /**
   The manifest as the build wrote it.
   */
  const manifest = JSON.parse(readFileSync(
    manifestPath,
    'utf8',
  ),) as SiteBuildManifest;
  if (manifest.build !== build) {
    throw new Error(
      `dist/site-build.json names build ${String(manifest.build,)} and this run was asked for ${build}. Nothing was published: the mirror would serve a tree that answers another build.`,
    );
  }
  return manifest;
}

//endregion Guards

//region The three steps

requireStampedBuild();
readDistManifest();

/**
 The collection this publish writes: the build id with its dots become dashes,
 because a collection name is lowercase a-z, 0-9 and `-`, from 1 to 63 characters,
 with no `-` at either end, and the name stays one a person can read back in
 `collections list`.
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
 The service every call names, or nothing when the store is local.
 */
const serviceArguments = service === '' || local ? [] : [`--fastly-service-id=${service}`,];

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
  console.log(`Running publish:fastly step: ${arguments_[0]}`,);
  /**
   The publisher's answer, which carries the status this program fails on.
   */
  const answer = spawnSync(
    CLI,
    arguments_,
    { stdio: 'inherit', },
  );
  if (answer.error !== undefined) {
    throw new Error(
      `publish:fastly could not run ${CLI}: ${String(answer.error,)}. Run \`mise run prepare:pnpm\` from the repository root, which installs the app's own dependencies.`,
    );
  }
  if (answer.status !== 0) {
    throw new Error(
      `publish:fastly step '${arguments_[0]}' answered ${String(answer.status,)}. Nothing after it ran, so live still serves the previous collection unless the step that failed was the clean.`,
    );
  }
}

console.log(
  `Fastly serves build ${build} from collection ${LIVE_COLLECTION}; the collection ${collection} is kept for ${COLLECTION_LIFETIME} as the rollback.`,
);

//endregion The three steps

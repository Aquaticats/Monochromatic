/**
 `publish:manifest`: write `dist/site-build.json` for the build the workflow
 stamped.

 The build id is the one string the release, the manifest and every check carry,
 so it comes from the command line rather than from a clock this task would read
 again: `publish:manifest -- --build <id>` writes that string into `build`.

 Run through `pants --no-pantsd export-codegen //package/ssg/aquati.cat:publish.manifest -- --build <id>`;
 `--commit`, `--dist` and `--content` exist for a build made from something other
 than a clean checkout, and are absent on the workflow's own run.
 */

import { resolve, } from 'node:path';

import { readContentLanguages, } from '../src/build/content-languages.ts';
import { writeSiteBuildManifest, } from '../src/build/publish-manifest.ts';

import { readHeadCommit, } from './git-commit.ts';
import {
  optionValues,
  parseOptions,
  requireOption,
} from './options.ts';

/**
 Default build output directory, relative to this package.
 */
const DEFAULT_DIST_DIR = 'dist';

/**
 Default content directory, relative to this package.
 */
const DEFAULT_CONTENT_DIR = 'src/content';

/**
 The options this task accepts.
 */
const MANIFEST_OPTIONS: ReadonlyMap<string, 'value'> = new Map([
  [
    '--build',
    'value',
  ],
  [
    '--commit',
    'value',
  ],
  [
    '--dist',
    'value',
  ],
  [
    '--content',
    'value',
  ],
],);

/**
 The package directory, which every default path is resolved against.
 */
const PACKAGE_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 The parsed command line.
 */
const parsed = parseOptions({
  argv: process.argv
    .slice(2,),
  spec: MANIFEST_OPTIONS,
},);

/**
 The build id the workflow computed, which no second clock may replace.
 */
const build = requireOption({
  parsed,
  flag: '--build',
},);

/**
 The commit to record, read from the checkout when the command line names none.
 */
const commit = optionValues({
  parsed,
  flag: '--commit',
},)[0] ?? await readHeadCommit({ cwd: PACKAGE_ROOT, },);

/**
 The build output directory to walk.
 */
const distDir = resolve(
  PACKAGE_ROOT,
  optionValues({
    parsed,
    flag: '--dist',
  },)[0] ?? DEFAULT_DIST_DIR,
);

/**
 The content directory whose languages the manifest records.
 */
const contentDirectory = resolve(
  PACKAGE_ROOT,
  optionValues({
    parsed,
    flag: '--content',
  },)[0] ?? DEFAULT_CONTENT_DIR,
);

/**
 The manifest as written.
 */
const manifest = await writeSiteBuildManifest({
  distDir,
  build,
  commit,
  languages: await readContentLanguages({ contentDir: contentDirectory, },),
},);

console.log(
  `wrote ${distDir}/site-build.json for build ${manifest.build}: ${String(Object.keys(manifest.files,)
    .length,)} files, languages ${manifest.languages
      .join(', ',)}, commit ${manifest.commit}`,
);

// Holds that the gate image serves an offline `file-enforcer check` from the browserslist data its base image carries.
//
// What:  builds the fixture the repository's own `browserslist` rule resolves (the rule's own text out of
//        `file-enforcer.config.jsonc`, plus `.browserslistrc` and `browserslist-data.lock.json` byte for byte), then
//        starts the gate image with no network: once as the image stands, where `file-enforcer write` and `check` must
//        both exit 0; and once with `HOME` pointed at an empty folder, which is the state an image without the data
//        gives, where the same rule must fail with `browserslist-fetch-failed` naming a tarball the lock pins.
// Why:   `file-enforcer`'s `browserslist` rule fetches a tarball the cache lacks on first use
//        (`package/file-enforcer/cli/src/kind_browserslist.rs`), and offline that fetch is the check's own failure. The
//        data reaches this image only through the wrapper's gate base image
//        (`package/git-policy/cli/native-test-base.Containerfile`), so a base image that stopped carrying it fails this
//        check instead of failing a merge.
// Why the second arm: an image whose check passes proves nothing until the same command is shown to fail when the data
//        is absent; that arm is the positive control for the first (`AGENTS.md` rule `QPC`).
//
// Usage: node e2e/the-gate-image-serves-an-offline-check.check.ts [--image <reference>]
//        The package's `test:gate-image` task runs it after `_dependency_build.gate-image` built the image;
//        `test:tooling` runs the other host-side checks and builds no image.

import {
  cp,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { GATE_IMAGE_TAG, } from '../gate-image-tag.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';
import {
  claims,
  DATA_LOCK,
  hold,
  inTheImage,
  type PinnedTarball,
  pinnedTarballsIn,
  podman,
  QUERY_FILE,
  REPOSITORY,
  REPOSITORY_CONFIG,
  theBrowserslistRuleIn,
} from './the-gate-image-offline-check-rule.ts';

//region The image and the fixture

/**
 The image this check starts: the reference a run gave with `--image`, else the one `build-gate-image.ts` builds.

 @param args - the run's words after the script name

 @returns the image reference the check starts

 @throws Error when `--image` names no reference

 @example
 ```ts
 theImage(['--image', 'localhost/x:y']); // 'localhost/x:y'
 ```
 */
function theImage(args: readonly string[],): string {
  /**
   Where `--image` is, or -1 when the run gave none.
   */
  const at = args.indexOf('--image',);
  if (at === (-1))
    return GATE_IMAGE_TAG;
  /**
   The image reference the run gave after `--image`.
   */
  const given = args[at + 1];
  if ((given === undefined) || (given === ''))
    throw new Error('--image needs an image reference');
  return given;
}

/**
 The folders this check's subject may write to, made or adopted before anything is pointed at them, and the folder an
 arm's tree is made under.
 */
const folders = await useTheHomeACheckWritesUnder({ name: 'the-gate-image-serves-an-offline-check', },);

/**
 The text of the one rule the repository's config states, which both arms resolve.
 */
const THE_RULE = theBrowserslistRuleIn({
  configText: await readFile(
    REPOSITORY_CONFIG,
    'utf8',
  ),
  configPath: REPOSITORY_CONFIG,
},);

/**
 Every tarball the data lock pins, as the reader's cache names it.
 */
const PINNED = pinnedTarballsIn(await readFile(
  join(
    REPOSITORY,
    DATA_LOCK,
  ),
  'utf8',
),);

/**
 Make one arm's tree: the rule's own text as a config of its own, and the two files that rule reads.

 @param arm - this arm's name, which is also its folder

 @returns the tree's path, ready to mount at `/work`

 @example
 ```ts
 const tree = await armTree({ arm: 'as-the-image-stands' });
 ```
 */
async function armTree({ arm, }: { readonly arm: string },): Promise<string> {
  /**
   This arm's tree.
   */
  const tree = join(
    folders.folder,
    'work',
    arm,
  );
  await mkdir(
    tree,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  await writeFile(
    join(
      tree,
      'file-enforcer.config.jsonc',
    ),
    `{\n  "rules": [\n    ${THE_RULE}\n  ]\n}\n`,
    { mode: 0o600, },
  );
  await Promise.all([
    QUERY_FILE,
    DATA_LOCK,
  ]
    .map(async function copyOne(file: string,): Promise<void> {
      await cp(
        join(
          REPOSITORY,
          file,
        ),
        join(
          tree,
          file,
        ),
      );
    },),);
  return tree;
}

/**
 The gate image this run is about.
 */
const image = theImage(process.argv
  .slice(2,),);

//endregion The image and the fixture

//region The image on this host

/**
 The answer `podman image exists` gave for the image this run is about, which the first claim reads and a failure quotes.
 */
const THE_IMAGE_IS_HERE = await podman({ words: [
  'image',
  'exists',
  image,
], },);

hold({
  claim: `the gate image ${image} is on this host, so this check has a subject to start${
     THE_IMAGE_IS_HERE.exited ? '' : `; podman said: ${THE_IMAGE_IS_HERE.said
       .trim()}`}`,
  holds: THE_IMAGE_IS_HERE.exited,
},);

//endregion The image on this host

//region The arm that is the image as it stands

/**
 The tree the first arm resolves and writes in.
 */
const AS_THE_IMAGE_STANDS = await armTree({ arm: 'as-the-image-stands', },);

/**
 What the first arm's `file-enforcer write` answered.
 */
const written = await inTheImage({
  words: [
    'file-enforcer',
    '--config',
    '/work/file-enforcer.config.jsonc',
    'write',
  ],
  image,
  tree: AS_THE_IMAGE_STANDS,
  readOnly: false,
},);

hold({
  claim: 'the image resolves the repository\'s browserslist rule offline, so its base image carries the pinned data',
  holds: written.exited,
},);

/**
 Read back the output the rule wrote on this host rather than trusting the container's own word.

 @returns the output's text, or an empty string when the rule wrote none

 @example
 ```ts
 const output = await readTheOutput();
 ```
 */
async function readTheOutput(): Promise<string> {
  try {
    return await readFile(
      join(
        AS_THE_IMAGE_STANDS,
        '.browserslistrc.resolved.local.json',
      ),
      'utf8',
    );
  }
  catch (caught) {
    if (Error.isError(caught,))
      return '';
    throw caught;
  }
}

/**
 The output the rule wrote, read back on this host rather than trusted to the container's own word.
 */
const THE_OUTPUT = await readTheOutput();

hold({
  claim: 'the rule resolved its query file into the output its config names, so the arm exercised the rule itself',
  holds: THE_OUTPUT.length > 0,
},);

/**
 What the first arm's `file-enforcer check` answered over the output that arm just wrote.
 */
const checked = await inTheImage({
  words: [
    'file-enforcer',
    '--config',
    '/work/file-enforcer.config.jsonc',
    'check',
  ],
  image,
  tree: AS_THE_IMAGE_STANDS,
  readOnly: false,
},);

hold({
  claim: 'the image\'s offline `file-enforcer check` is clean, so the image serves the check',
  holds: checked.exited
    && checked.said
      .includes('check-clean',),
},);

/**
 What the cache the image was built with holds, listed in the same image with no network.
 */
const listed = await inTheImage({
  words: [
    'sh',
    '-c',
    'ls /root/.cache/browserslist',
  ],
  image,
  tree: AS_THE_IMAGE_STANDS,
  readOnly: true,
},);

for (const tarball of PINNED) {
  hold({
    claim: `root's cache holds ${tarball.name} ${tarball.version} under the digest the lock pins`,
    holds: listed.said
      .includes(tarball.cachedAs,),
  },);
}

//endregion The arm that is the image as it stands

//region The arm with the data absent

/**
 The tree the second arm resolves in, which holds no output of the first arm's.
 */
const WITH_THE_DATA_ABSENT = await armTree({ arm: 'with-the-data-absent', },);

/**
 The home the second arm is given: a folder of this check's own that holds no cache, which is the state an image whose
 base carries no pinned data gives.

The path is the container's own, which holds nothing and needs no fixture folder of this host's: what the arm needs is a
home with no cache in it, not one with a file this check wrote.
 */
const AN_EMPTY_HOME = '/an-empty-home';

/**
 What the second arm's `file-enforcer write` answered.
 */
const refused = await inTheImage({
  words: [
    'file-enforcer',
    '--config',
    '/work/file-enforcer.config.jsonc',
    'write',
  ],
  image,
  tree: WITH_THE_DATA_ABSENT,
  readOnly: false,
  home: AN_EMPTY_HOME,
},);

hold({
  claim: 'with no data in the home it reads, the same rule fails instead of resolving',
  holds: !refused.exited,
},);

hold({
  claim: 'that failure is the cache\'s own: `browserslist-fetch-failed`, naming a tarball the lock pins',
  holds: refused.said
    .includes('browserslist-fetch-failed',)
    && PINNED.some(function isNamed(tarball: PinnedTarball,): boolean {
      return refused.said
        .includes(`${tarball.name}-${tarball.version}.tgz`,);
    },),
},);

//endregion The arm with the data absent

console.log(`the gate image serves an offline check, with ${String(claims.length,)} claims held`,);

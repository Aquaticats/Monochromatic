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

import { spawnSync, } from 'node:child_process';
import {
  cpSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import { userInfo, } from 'node:os';
import { join, } from 'node:path';

import { GATE_IMAGE_TAG, } from '../gate-image-tag.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';

//region The bounds this check runs under

/**
 The one sentence every claim of this check fails with, so a reader of a failed run knows which file to read.
 */
const THE_CLAIM_IT_BREAKS = 'the gate image no longer serves an offline check';

/**
 The shared container limits and the two argument builders of `package/mutation-test/cli-cargo-mutants`, loaded at run time because this
 package's TypeScript project holds only its own files, as `build-gate-image.ts` loads them.
 */
const {
  defaultContainerLimits,
  runLimitArguments
} = await import(
  new URL(
    '../../../mutation-test/cli-cargo-mutants/src/container-limits.ts',
    import.meta.url,
  ).href,
) as {
  readonly defaultContainerLimits: {
    readonly memory: string;
    readonly cpus: number;
    readonly pidsLimit: number;
  };
  readonly runLimitArguments: (bounds: {
    readonly limits: {
      readonly memory: string;
      readonly cpus: number;
      readonly pidsLimit: number;
    };
    readonly withPidsLimit: boolean;
  },) => readonly string[];
};

/**
 Milliseconds one container of this check may take.

 The reader's own bound on one download is 60 seconds (`package/browserslist/core-rust/src/fetch.rs`), so a container
 that has not answered by five of those is one this check stops rather than one it waits on, whatever the network and the
 host are doing.
 */
const CONTAINER_TIMEOUT_MILLISECONDS = 300_000;

/**
 The `XDG_RUNTIME_DIR` every arm is given: a short path that holds nothing, so the linter falls back to a socket under the
 home it is given.

 `file-enforcer` refuses a socket path longer than 100 bytes
 (`package/file-enforcer/core-rust/src/runtime_dir.rs`), and the home the second arm names is empty, so the fallback's
 path is the short one either arm needs.
 */
const THE_CONTAINER_RUNTIME_DIRECTORY = '/runtime';

//endregion The bounds this check runs under

//region The paths this check reads

/**
 This package's own directory.
 */
const PACKAGE = join(
  import.meta.dirname,
  '..',
);

/**
 The repository root, three directories above this package, which holds the rule, the query file and the data lock.
 */
const REPOSITORY = join(
  PACKAGE,
  '..',
  '..',
  '..',
);

/**
 The repository's linter config, whose `browserslist` rule this check resolves rather than a copy of it.
 */
const REPOSITORY_CONFIG = join(
  REPOSITORY,
  'file-enforcer.config.jsonc',
);

/**
 The query file the rule resolves.
 */
const QUERY_FILE = '.browserslistrc';

/**
 The data lock that names the pinned tarballs and their sha512 digests.
 */
const DATA_LOCK = 'browserslist-data.lock.json';

//endregion The paths this check reads

//region Holding claims

/**
 Every claim this check has held so far, in the order it held them.
 */
const claims: string[] = [];

/**
 Hold one claim, which throws and ends the check when it no longer holds.

 @param claim - what the check asserts, in the words a reader needs when it fails

 @param holds - whether it held

 @throws Error naming the claim that no longer holds

 @example
 ```ts
 hold({ claim: 'the cache holds the pinned tarball', holds: listed.includes(name) });
 ```
 */
function hold({
  claim,
  holds,
}: {
  readonly claim: string;
  readonly holds: boolean;
},): void {
  if (!holds)
    throw new Error(`${THE_CLAIM_IT_BREAKS}: ${claim}`,);
  claims.push(claim,);
  console.log(`held: ${claim}`,);
}

//endregion Holding claims

//region The rule out of the repository's config

/**
 The text of the one rule object in the repository's config whose `kind` is `browserslist`, copied byte for byte.

 The object is found by matching braces from the `{` before its `kind`, because the config is JSON with comments and this
 check reads no JSON-with-comments parser; the depth count therefore counts the braces its comments hold too, which is
 why the object is taken by depth rather than by line.

 @param configText - the text of `file-enforcer.config.jsonc`

 @returns the rule object's own text, its braces included

 @throws Error naming what the config holds instead, when it holds no such rule or more than one

 @example
 ```ts
 theBrowserslistRuleIn('{"rules":[{"kind":"browserslist","id":"t"}]}'); // '{"kind":"browserslist","id":"t"}'
 ```
 */
function theBrowserslistRuleIn(configText: string,): string {
  /**
   The words that give one rule object of this kind, which the config writes once.
   */
  const marker = '"kind": "browserslist"';
  /**
   Where that marker is, or -1 when the config holds none.
   */
  const at = configText.indexOf(marker,);
  if ((at === (-1)) || (configText.indexOf(
    marker,
    at + 1,
  ) !== (-1))) {
    throw new Error(
      `the repository's linter config holds ${at === (-1) ? 'no' : 'more than one'} rule marked \`${marker}\`, so this `
        + `check cannot name the one rule it resolves; read ${REPOSITORY_CONFIG}`,
    );
  }
  /**
   The rule object's own opening brace, which is the nearest one before its kind.
   */
  const opens = configText.lastIndexOf(
    '{',
    at,
  );
  if (opens === (-1))
    throw new Error(`the rule marked \`${marker}\` at ${REPOSITORY_CONFIG} has no opening brace before it`);
  /**
   The depth of braces open at the cursor, which starts at the rule's own opening brace.
   */
  let depth = 0;
  for (let cursor = opens; cursor < configText.length; cursor += 1) {
    if (configText[cursor] === '{') {
      depth += 1;
    }
    else if (configText[cursor] === '}') {
      depth -= 1;
      if (depth === 0)
        return configText.slice(
          opens,
          cursor + 1,
        );
    }
  }
  throw new Error(`the rule marked \`${marker}\` at ${REPOSITORY_CONFIG} never closes its object`);
}

/**
 One tarball the data lock pins, as the reader stores it in its cache.
 */
type PinnedTarball = {
  /**
   The package's npm name, such as `caniuse-lite`.
   */
  readonly name: string;
  /**
   The version the lock pins.
   */
  readonly version: string;
  /**
   The file name the reader gives the verified tarball in its cache.
   */
  readonly cachedAs: string;
};

/**
 Every tarball one data lock pins, each with the cache file name the reader gives it.

 The reader names a cached tarball after the hex of the digest the lock pins (`cache_key` in
 `package/browserslist/core-rust/src/integrity.rs`, which `source.rs` joins onto the cache directory), so this reads back
 what a cache served from this lock must hold.

 @param lockText - the text of `browserslist-data.lock.json`

 @returns one tarball per pinned package, in the order the lock lists them

 @throws Error when the lock's text is not JSON, or an entry is not the version and integrity the reader reads

 @example
 ```ts
 pinnedTarballsIn('{"caniuse-lite":{"version":"1.0.0","integrity":"sha512-..."}}');
 ```
 */
function pinnedTarballsIn(lockText: string,): readonly PinnedTarball[] {
  /**
   The lock as the reader parses it.
   */
  const lock = JSON.parse(lockText,) as Record<string, unknown>;
  /**
   The lock's keys that pin no tarball: its format version and the Firefox ESR value.
   */
  const notPackages = [
    'lockVersion',
    'firefoxEsr',
  ];
  const pinned: PinnedTarball[] = [];
  for (const [name, entry,] of Object.entries(lock,)) {
    if (notPackages.includes(name,))
      continue;
    const {
      version,
      integrity,
    } = entry as {
      readonly version: string;
      readonly integrity: string
    };
    pinned.push({
      name,
      version,
      cachedAs: `${Buffer.from(
        integrity.replace(/^sha512-/, '',),
        'base64',
      )
        .toString('hex',)}.tgz`,
    },);
  }
  return pinned;
}

//endregion The rule out of the repository's config

//region Starting one container

/**
 What one container answered.
 */
type ContainerAnswer = {
  /**
   Whether its command exited 0.
   */
  readonly exited: boolean;
  /**
   Its two streams joined, which is where a refusal's own sentence is read.
   */
  readonly said: string;
};

/**
 The environment `podman` is started with: this host's own image store, whatever home this check's subject is given.

 `podman` keeps a rootless image store under `$HOME/.local/share/containers/storage`, and the fixture home this check is
 handed (`fixture.the-home-a-check-writes-under.ts`) would hide the store the gate image was built into. So the home and
 the runtime folder are named from the account itself, in `/etc/passwd` and by this process's user id, and the three
 folder variables a fixture may have redirected are dropped.

 @returns the environment every `podman` call of this check is started with

 @example
 ```ts
 podman({ words: ['image', 'exists', image], environment: theAccountContainerEnvironment() });
 ```
 */
function theAccountContainerEnvironment(): Record<string, string> {
  const environment: Record<string, string> = {};
  for (const [name, value,] of Object.entries(process.env,)) {
    if (value !== undefined)
      environment[name] = value;
  }
  environment.HOME = userInfo()
    .homedir;
  environment.XDG_RUNTIME_DIR = `/run/user/${String(userInfo()
    .uid,)}`;
  for (const redirected of [
    'XDG_CONFIG_HOME',
    'XDG_DATA_HOME',
    'XDG_STATE_HOME',
  ])
    delete environment[redirected];
  return environment;
}

/**
 Start one `podman` command under the shared bound of this host's containers.

 @param words - everything `podman` is told, its own subcommand first

 @returns what it answered

 @example
 ```ts
 const answer = podman({ words: ['image', 'exists', 'localhost/x:y'] });
 ```
 */
function podman({ words, }: { readonly words: readonly string[] },): ContainerAnswer {
  const result = spawnSync(
    'podman',
    [...words,],
    {
      encoding: 'utf8',
      env: theAccountContainerEnvironment(),
      timeout: CONTAINER_TIMEOUT_MILLISECONDS,
    },
  );
  if (result.error)
    throw result.error;
  return {
    exited: result.status === 0,
    said: `${result.stdout ?? ''}${result.stderr ?? ''}`,
  };
}

/**
 One command inside the gate image, with no network, no privilege and the arm's tree at `/work`.
 */
type InTheImage = {
  /**
   The container's own command line.
   */
  readonly words: readonly string[];
  /**
   The image to start.
   */
  readonly image: string;
  /**
   The arm's tree, mounted at `/work`.
   */
  readonly tree: string;
  /**
   Whether the tree is mounted read-only.
   */
  readonly readOnly: boolean;
  /**
   The `HOME` the command is given, or nothing for the image's own.
   */
  readonly home?: string | undefined;
};

/**
 Run one command inside the gate image.

 @param command - the command, the image, and the tree mounted for it

 @returns what it answered

 @example
 ```ts
 inTheImage({ words: ['file-enforcer', 'check'], image, tree, readOnly: false });
 ```
 */
function inTheImage({
  words,
  image,
  tree,
  readOnly,
  home,
}: InTheImage,): ContainerAnswer {
  return podman({
    words: [
      'run',
      '--rm',
      '--init',
      '--network=none',
      ...runLimitArguments({
        limits: defaultContainerLimits,
        withPidsLimit: true,
      },),
      '--env',
      `XDG_RUNTIME_DIR=${THE_CONTAINER_RUNTIME_DIRECTORY}`,
      ...(home === undefined ? [] : [
        '--env',
        `HOME=${home}`,
      ]),
      '--volume',
      `${tree}:/work${readOnly ? ':ro' : ''}`,
      '--workdir',
      '/work',
      image,
      ...words,
    ],
  },);
}

//endregion Starting one container

//region The image and the fixture

/**
 The image this check starts: the reference a run gave with `--image`, else the one `build-gate-image.ts` builds.
 */
function theImage(args: readonly string[],): string {
  /**
   Where `--image` is, or -1 when the run gave none.
   */
  const at = args.indexOf('--image',);
  if (at === (-1))
    return GATE_IMAGE_TAG;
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
const THE_RULE = theBrowserslistRuleIn(readFileSync(
  REPOSITORY_CONFIG,
  'utf8',
),);

/**
 Every tarball the data lock pins, as the reader's cache names it.
 */
const PINNED = pinnedTarballsIn(readFileSync(
  join(REPOSITORY, DATA_LOCK,),
  'utf8',
),);

/**
 Make one arm's tree: the rule's own text as a config of its own, and the two files that rule reads.

 @param arm - this arm's name, which is also its folder

 @returns the tree's path, ready to mount at `/work`

 @example
 ```ts
 const tree = armTree({ arm: 'as-the-image-stands' });
 ```
 */
function armTree({ arm, }: { readonly arm: string },): string {
  /**
   This arm's tree.
   */
  const tree = join(
    folders.folder,
    'work',
    arm,
  );
  mkdirSync(
    tree,
    { recursive: true, mode: 0o700, },
  );
  writeFileSync(
    join(
      tree,
      'file-enforcer.config.jsonc',
    ),
    `{\n  "rules": [\n    ${THE_RULE}\n  ]\n}\n`,
    { mode: 0o600, },
  );
  for (const file of [
    QUERY_FILE,
    DATA_LOCK,
  ])
    cpSync(
      join(REPOSITORY, file,),
      join(tree, file,),
    );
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
const THE_IMAGE_IS_HERE = podman({ words: [
  'image',
  'exists',
  image,
], },);

hold({
  claim: `the gate image ${image} is on this host, so this check has a subject to start${
     THE_IMAGE_IS_HERE.exited ? '' : `; podman said: ${THE_IMAGE_IS_HERE.said.trim()}`}`,
  holds: THE_IMAGE_IS_HERE.exited,
},);

//endregion The image on this host

//region The arm that is the image as it stands

/**
 The tree the first arm resolves and writes in.
 */
const AS_THE_IMAGE_STANDS = armTree({ arm: 'as-the-image-stands', },);

/**
 What the first arm's `file-enforcer write` answered.
 */
const written = inTheImage({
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
 The output the rule wrote, read back on this host rather than trusted to the container's own word.
 */
const THE_OUTPUT = ((): string => {
  try {
    return readFileSync(
      join(AS_THE_IMAGE_STANDS, '.browserslistrc.resolved.local.json',),
      'utf8',
    );
  }
  catch {
    return '';
  }
})();

hold({
  claim: 'the rule resolved its query file into the output its config names, so the arm exercised the rule itself',
  holds: THE_OUTPUT.length > 0,
},);

/**
 What the first arm's `file-enforcer check` answered over the output that arm just wrote.
 */
const checked = inTheImage({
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
const listed = inTheImage({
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
const WITH_THE_DATA_ABSENT = armTree({ arm: 'with-the-data-absent', },);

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
const refused = inTheImage({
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
      return refused.said.includes(`${tarball.name}-${tarball.version}.tgz`,);
    },),
},);

//endregion The arm with the data absent

console.log(`the gate image serves an offline check, with ${String(claims.length,)} claims held`,);

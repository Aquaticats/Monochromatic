/**
 The rule, pinned tarballs and container runner the gate image offline check resolves and starts.

 The check itself reads these so its two arms use one copy of the rule text, the lock's cache names and the
 shared container bounds.
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { userInfo, } from 'node:os';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

//region Holding claims

/**
 The one sentence every claim of this check fails with, so a reader of a failed run knows which file to read.
 */
export const THE_CLAIM_IT_BREAKS = 'the gate image no longer serves an offline check';

/**
 Every claim this check has held so far, in the order it held them.
 */
export const claims: string[] = [];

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
export function hold({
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

//region The container bounds this check runs under

/**
 The shared container limits and the two argument builders of `package/mutation-test/cli-cargo-mutants`, loaded at run
 time because this package's TypeScript project holds only its own files, as `build-gate-image.ts` loads them.

 `memory` is the container's memory bound word, `cpus` its processor count and `pidsLimit` its process cap.
 */
type ContainerLimits = {
  readonly memory: string;
  readonly cpus: number;
  readonly pidsLimit: number;
};

/**
 The bounds object one `podman run` limit call is given.

 `withPidsLimit` adds the process cap arguments; `limits` holds the memory, processor and process values.
 */
type RunLimitBounds = {
  readonly limits: ContainerLimits;
  readonly withPidsLimit: boolean;
};

/**
 Whether a value is a plain record, so its named fields can be read without a type assertion.

 @param value - the loaded or parsed value to inspect

 @returns whether the value holds named fields

 @example
 ```ts
 isRecord(value); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 The loaded container limits module as this check calls it.

 `defaultContainerLimits` carries the shared bounds; `runLimitArguments` turns one bounds object into its argument
 words.
 */
type ContainerLimitsModule = {
  readonly defaultContainerLimits: ContainerLimits;
  readonly runLimitArguments: (bounds: RunLimitBounds,) => readonly string[];
};

/**
 The shared bounds object in a value the module loaded, checked field by field.

 @param value - the candidate bounds object

 @returns the bounds object once every field reads as its type

 @throws Error when a field is missing or of another type

 @example
 ```ts
 containerLimitsOf({ memory: '4GiB', cpus: 4, pidsLimit: 4096 });
 ```
 */
function containerLimitsOf(value: unknown,): ContainerLimits {
  if (!isRecord(value,))
    throw new Error('container limits are not an object',);
  /**
   The bounds fields read out of the candidate object.
   */
  const {
    memory,
    cpus,
    pidsLimit,
  } = value;
  if (((typeof memory) !== 'string') || ((typeof cpus) !== 'number')
    || ((typeof pidsLimit) !== 'number'))
    throw new Error('container limits left out memory, cpus or pidsLimit',);
  return {
    memory,
    cpus,
    pidsLimit,
  };
}

/**
 The limits module loaded at run time, checked against its expected shape.

 @param value - what the dynamic import answered

 @returns the checked module

 @throws Error when the module lacks a builder or its bounds object

 @example
 ```ts
 const limits = containerLimitsModuleOf(loaded);
 ```
 */
function containerLimitsModuleOf(value: unknown,): ContainerLimitsModule {
  if (!isRecord(value,))
    throw new Error('the container limits module is not an object',);
  /**
   The shared bounds and the argument builder read out of the loaded module.
   */
  const {
    defaultContainerLimits,
    runLimitArguments,
  } = value;
  if ((typeof runLimitArguments) !== 'function')
    throw new Error('the container limits module exports no runLimitArguments',);
  return {
    defaultContainerLimits: containerLimitsOf(defaultContainerLimits,),
    runLimitArguments: function runLimitArgumentsOf(bounds: RunLimitBounds,): readonly string[] {
      /**
       What the builder answered, checked as a word list before use.
       */
      const words: unknown = Reflect.apply(
        runLimitArguments,
        undefined,
        [bounds,],
      );
      if (!Array.isArray(words,))
        throw new Error('runLimitArguments answered no word list',);
      return words.filter(function isWord(word: unknown,): word is string {
        return (typeof word) === 'string';
      },);
    },
  };
}

/**
 What the dynamic import of the container limits module answered.
 */
const loadedContainerLimits: unknown = await import(
  new URL(
    '../../../mutation-test/cli-cargo-mutants/src/container-limits.ts',
    import.meta.url,
  ).href,
);

/**
 The shared bounds and argument builder of `package/mutation-test/cli-cargo-mutants`.
 */
const {
  defaultContainerLimits,
  runLimitArguments,
} = containerLimitsModuleOf(loadedContainerLimits,);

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
export const THE_CONTAINER_RUNTIME_DIRECTORY: string = '/runtime';

//endregion The container bounds this check runs under

//region The rule out of the repository's config

/**
 The text of the one rule object in the repository's config whose `kind` is `browserslist`, copied byte for byte.

 The object is found by matching braces from the `{` before its `kind`, because the config is JSON with comments and this
 check reads no JSON-with-comments parser; the depth count therefore counts the braces its comments hold too, which is
 why the object is taken by depth rather than by line.

 @param configText - the text of `file-enforcer.config.jsonc`

 @param configPath - the config's path, named in the error when the config holds no such rule or more than one

 @returns the rule object's own text, its braces included

 @throws Error naming what the config holds instead, when it holds no such rule or more than one

 @example
 ```ts
 theBrowserslistRuleIn({ configText: '{"rules":[{"kind":"browserslist","id":"t"}]}', configPath: 'file-enforcer.config.jsonc' });
 ```
 */
export function theBrowserslistRuleIn({
  configText,
  configPath,
}: {
  readonly configText: string;
  readonly configPath: string;
},): string {
  /**
   The words that give one rule object of this kind, which the config writes once.
   */
  const marker = '"kind": "browserslist"';
  /**
   Where that marker is, or -1 when the config holds none.
   */
  const at = configText.indexOf(marker,);
  if ((at === (-1)) || configText.includes(
    marker,
    at + 1,
  )) {
    throw new Error(
      `the repository's linter config holds ${at === (-1) ? 'no' : 'more than one'} rule marked \`${marker}\`, so this `
        + `check cannot name the one rule it resolves; read ${configPath}`,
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
    throw new Error(`the rule marked \`${marker}\` at ${configPath} has no opening brace before it`);
  /**
   The depth of braces open at the cursor, which starts at the rule's own opening brace.
   */
  const scan = { depth: 0, };
  for (let cursor = opens; cursor < configText.length; cursor += 1) {
    if (configText[cursor] === '{') {
      scan.depth += 1;
    }
    else if (configText[cursor] === '}') {
      scan.depth -= 1;
      if (scan.depth === 0)
        return configText.slice(
          opens,
          cursor + 1,
        );
    }
  }
  throw new Error(`the rule marked \`${marker}\` at ${configPath} never closes its object`);
}

//endregion The rule out of the repository's config

//region The tarballs one data lock pins

/**
 One tarball the data lock pins, as the reader stores it in its cache.
 */
export type PinnedTarball = {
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
 The cache file name the reader gives one verified tarball: the hex of the base64 integrity value.

 @param integrity - the lock's `sha512-` prefixed integrity value

 @returns the cache file name, which ends in `.tgz`

 @example
 ```ts
 cachedTarballName('sha512-AAAA'); // '000000.tgz'
 ```
 */
function cachedTarballName(integrity: string,): string {
  /**
   The integrity value without its `sha512-` prefix.
   */
  const encoded = integrity.startsWith('sha512-',) ? integrity.slice('sha512-'.length,) : integrity;
  return `${Buffer.from(
    encoded,
    'base64',
  )
    .toString('hex',)}.tgz`;
}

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
export function pinnedTarballsIn(lockText: string,): readonly PinnedTarball[] {
  /**
   The lock as the reader parses it.
   */
  const lock: unknown = JSON.parse(lockText,);
  if (!isRecord(lock,))
    throw new Error('the data lock is not a JSON object',);
  /**
   The lock's keys that pin no tarball: its format version and the Firefox ESR value.
   */
  const notPackages = new Set([
    'lockVersion',
    'firefoxEsr',
  ]);
  /**
   The pinned tarballs read so far.
   */
  const pinned: PinnedTarball[] = [];
  for (const [name, entry,] of Object.entries(lock,)) {
    if (notPackages.has(name,))
      continue;
    if (!isRecord(entry,))
      throw new Error(`the data lock's entry for ${name} is not an object`,);
    /**
     The version and integrity fields read out of this lock entry.
     */
    const {
      version,
      integrity,
    } = entry;
    if (((typeof version) !== 'string') || ((typeof integrity) !== 'string'))
      throw new Error(`the data lock's entry for ${name} holds no version and integrity`,);
    pinned.push({
      name,
      version,
      cachedAs: cachedTarballName(integrity,),
    },);
  }
  return pinned;
}

//endregion The tarballs one data lock pins

//region Starting one container

/**
 What one container answered.
 */
export type ContainerAnswer = {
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
 await podman({ words: ['image', 'exists', image], environment: theAccountContainerEnvironment() });
 ```
 */
function theAccountContainerEnvironment(): Record<string, string> {
  /**
   The redirected folder variables `podman` is not given.
   */
  const dropped = new Set([
    'XDG_CONFIG_HOME',
    'XDG_DATA_HOME',
    'XDG_STATE_HOME',
  ]);
  /**
   The environment so far, holding every defined variable that is not dropped.
   */
  const environment: Record<string, string> = {};
  for (const [name, value,] of Object.entries(process.env,)) {
    if ((value !== undefined) && (!dropped.has(name,)))
      environment[name] = value;
  }
  environment.HOME = userInfo()
    .homedir;
  environment.XDG_RUNTIME_DIR = `/run/user/${String(userInfo()
    .uid,)}`;
  return environment;
}

/**
 Start one `podman` command under the shared bound of this host's containers.

 @param words - everything `podman` is told, its own subcommand first

 @returns what it answered

 @throws Error when `podman` could not be started at all

 @example
 ```ts
 const answer = await podman({ words: ['image', 'exists', 'localhost/x:y'] });
 ```
 */
export async function podman({ words, }: { readonly words: readonly string[] },): Promise<ContainerAnswer> {
  /**
   The `podman` child that answers one container question.
   */
  const child = spawn(
    'podman',
    [...words,],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      env: theAccountContainerEnvironment(),
      timeout: CONTAINER_TIMEOUT_MILLISECONDS,
    },
  );
  /**
   The child's standard output stream, which the pipes give.
   */
  const outStream = child.stdout;
  /**
   The child's standard error stream, which the pipes give.
   */
  const errStream = child.stderr;
  if ((outStream === null) || (errStream === null))
    throw new Error('podman did not get pipes for its output',);
  await once(
    child,
    'spawn',
  );
  /**
   The command's stdout, stderr and close event, gathered together.
   */
  const [out, err, closed,] = await Promise.all([
    text(outStream,),
    text(errStream,),
    once(
      child,
      'close',
    ),
  ]);
  /**
   The exit status the child ended with, which is a number when it ended by itself.
   */
  const status: unknown = closed[0];
  return {
    exited: status === 0,
    said: `${out}${err}`,
  };
}

//endregion Starting one container

//region A command inside the gate image

/**
 One command inside the gate image, with no network, no privilege and the arm's tree at `/work`.
 */
export type InTheImage = {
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
  readonly home?: string;
};

/**
 Run one command inside the gate image.

 @param words - the command line inside the image

 @param image - the image to start

 @param tree - the arm's tree, mounted at `/work`

 @param readOnly - whether the tree is mounted read-only

 @param home - the `HOME` the command is given, or nothing for the image's own

 @returns what it answered

 @example
 ```ts
 await inTheImage({ words: ['file-enforcer', 'check'], image, tree, readOnly: false });
 ```
 */
export async function inTheImage({
  words,
  image,
  tree,
  readOnly,
  home,
}: InTheImage,): Promise<ContainerAnswer> {
  return await podman({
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

//endregion A command inside the gate image

//region Paths of the repository this rule lives in

/**
 This package's own directory.
 */
export const PACKAGE: string = join(
  import.meta.dirname,
  '..',
);

/**
 The repository root, three directories above this package, which holds the rule, the query file and the data lock.
 */
export const REPOSITORY: string = join(
  PACKAGE,
  '..',
  '..',
  '..',
);

/**
 The repository's linter config, whose `browserslist` rule this check resolves rather than a copy of it.
 */
export const REPOSITORY_CONFIG: string = join(
  REPOSITORY,
  'file-enforcer.config.jsonc',
);

/**
 The query file the rule resolves.
 */
export const QUERY_FILE: string = '.browserslistrc';

/**
 The data lock that names the pinned tarballs and their sha512 digests.
 */
export const DATA_LOCK: string = 'browserslist-data.lock.json';

//endregion Paths of the repository this rule lives in

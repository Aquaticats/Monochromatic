/**
 Stand-ins and evidence readers for the tests that start `forbidden-strings-test-container`.

 The command runs on a disposable copy of the repository with stand-ins for Node, Cargo, Podman, Git and rustc: no
 dependency is vendored, no image built and no container started. A person reads its exit status and the evidence folder
 it leaves, so both are read here.
 */
import assert from 'node:assert/strict';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type Ending,
  makeRepositoryCopy,
  type RepositoryCopy,
  SCANNER,
  startIn,
  writeInto,
  writeStandIns,
} from './repository-copy-for-started-command-tests.ts';

/**
 CachyOS reference the stand-in resolver chooses for this host.
 */
export const RESOLVED_BASE = 'docker.io/cachyos/cachyos-v4:latest';

/**
 Made-up content-addressed ID the stand-in Podman reports for the base image.
 */
export const BASE_ID = 'sha256:stand-in-base';

/**
 The same ID without its prefix, as a manifest records it.
 */
export const BASE_ID_DIGITS: string = BASE_ID.slice('sha256:'.length);

/**
 Made-up Git version line the stand-in image reports.
 */
export const GIT_VERSION = 'git version 2.99.0-stand-in';

/**
 Made-up commit the stand-in Git names.
 */
export const HEAD = 'stand-in-head';

/**
 Made-up image the stand-in build writes.
 */
export const IMAGE = 'sha256:stand-in-image';

/**
 Exit status Cargo ends with when a test fails.
 */
export const TESTS_FAILED = 101;

/**
 Cargo command of the debug tests, which the image runs when no option is given.
 */
export const DEBUG_TESTS = [
  'cargo',
  'test',
  '--offline',
  '--locked',
  '--all-targets',
  '--all-features',
  '--',
  '--test-threads=1',
] as const;

/**
 Folder of a copy that holds the build contexts.
 */
export const CONTEXTS: string = `${SCANNER}/node_modules/.monochromatic/forbidden-strings`;

/**
 What a manifest of the evidence holds, as far as these tests read it.
 */
export type Manifest = {
  readonly command: readonly string[];
  readonly base: string;
  readonly baseImageId: string;
  readonly image: string;
  readonly head: string;
  readonly version: string;
  readonly sources: readonly { readonly path: string; }[];
  readonly tools: Readonly<Record<string, string>>;
};

/**
 What the stand-in Podman answers for the base image pull and inspect.
 */
export type BaseStandIn = {
  readonly resolverStatus?: number;
  readonly resolverText?: string;
  readonly pullStatus?: number;
  readonly inspectStatus?: number;
  readonly inspectId?: string;
  readonly gitVersion?: string;
};

/**
 What a stand-in recorded: the program, its verb, then its arguments or what it was given.
 */
export type Start = readonly unknown[];

/**
 What the stand-in Podman saw of one build.
 */
export type Build = {
  readonly network: boolean;
  readonly pullNever: boolean;
  readonly baseArgument: boolean;
  readonly containerfile: string;
  readonly mapping: string;
};

/**
 Stand-ins for the five programs the command starts. Node answers the CachyOS image resolver; Cargo writes the source
 mapping `cargo vendor` prints; Podman pulls and inspects the base, writes the image id, keeps the Containerfile it was
 given, answers the Git check and ends the verification container with `status`.

 @param status - exit status of the verification container

 @param base - answers of the base image pull and inspect

 @returns program bodies by name

 @example
 ```ts
 const bodies = standInsFor({ status: 0 });
 ```
 */
export function standInsFor({
  status,
  base = {},
}: {
  readonly status: number;
  readonly base?: BaseStandIn;
},): Readonly<Record<string, string>> {
  /**
   Exit status of the stand-in base pull.
   */
  const pullStatus = base.pullStatus ?? 0;
  /**
   Exit status of the stand-in base inspect.
   */
  const inspectStatus = base.inspectStatus ?? 0;
  /**
   ID text the stand-in base inspect prints.
   */
  const inspectId = base.inspectId ?? BASE_ID;
  /**
   Exit status of the stand-in resolver.
   */
  const resolverStatus = base.resolverStatus ?? 0;
  /**
   Resolver output line the stand-in writes.
   */
  const resolverText = base.resolverText ?? `CACHYOS_IMAGE=${RESOLVED_BASE}`;
  /**
   Git version line the stand-in image reports.
   */
  const gitVersion = base.gitVersion ?? GIT_VERSION;
  return {
    cargo: `record(['cargo', ...args])
const vendor = args.at(-1)
fs.mkdirSync(vendor, { recursive: true })
process.stdout.write('[source.vendored-sources]\\ndirectory = ' + JSON.stringify(vendor) + '\\n')`,
    git: `record(['git', ...args])
process.stdout.write('${HEAD}\\n')`,
    node: `record(['node', 'resolve-base', args.at(-1)])
if (${String(resolverStatus,)} !== 0) process.stderr.write('resolver failed stand-in\\n')
process.stdout.write(${JSON.stringify(`${resolverText}\n`,)})
process.exitCode = ${String(resolverStatus,)}`,
    rustc: `record(['rustc', ...args])
const sysroot = require('node:path').join(process.env.HOME, 'sysroot')
if (args.includes('sysroot')) process.stdout.write(sysroot + '\\n')
else process.stdout.write('rustc stand-in\\n')`,
    podman: `const program = 'podman'
if (args[0] === 'pull') {
  record([program, 'pull', args.at(-1)])
  if (${String(pullStatus,)} !== 0) process.stderr.write('pull failed stand-in\\n')
  process.exitCode = ${String(pullStatus,)}
} else if ((args[0] === 'image') && (args[1] === 'inspect')) {
  record([program, 'image', 'inspect', args[2]])
  if (${JSON.stringify(inspectId,)} !== '') process.stdout.write(${JSON.stringify(`${inspectId}\n`,)})
  process.exitCode = ${String(inspectStatus,)}
} else if (args[0] === 'build') {
  const context = args.at(-1)
  record([program, 'build', {
    network: args.includes('--network=none'),
    pullNever: args.includes('--pull=never'),
    baseArgument: args.includes('CACHYOS_IMAGE=${RESOLVED_BASE}'),
    containerfile: fs.readFileSync(context + '/Containerfile', 'utf8'),
    mapping: fs.readFileSync(context + '/cargo-config/config.toml', 'utf8'),
  }])
  fs.writeFileSync(args[args.indexOf('--iidfile') + 1], '${IMAGE}\\n')
} else if (args.at(-1) === '--version') {
  record([program, 'git-version', args.at(-3)])
  process.stdout.write(${JSON.stringify(`${gitVersion}\n`,)})
} else {
  record([program, 'run', args.at(-1)])
  process.stdout.write('the container ran\\n')
  process.exitCode = ${String(status,)}
}`,
  };
}

/**
 Run the command on a fresh copy.

 @param options - command-line arguments

 @param status - exit status of the verification container

 @param base - answers of the base image pull and inspect

 @returns the copy, the stand-ins' record and how the command ended

 @example
 ```ts
 const { copy, ended } = await verify({ options: [], status: 0 });
 ```
 */
export async function verify({
  options,
  status,
  base,
}: {
  readonly options: readonly string[];
  readonly status: number;
  readonly base?: BaseStandIn;
},): Promise<{
  readonly copy: RepositoryCopy;
  readonly record: string;
  readonly ended: Ending;
}> {
  /**
   The disposable repository.
   */
  const copy = await makeRepositoryCopy('test-container',);
  /**
   The command's whole `PATH`.
   */
  const programs = join(
    copy.root,
    'programs',
  );
  /**
   Record of the stand-ins' starts.
   */
  const record = join(
    copy.root,
    'asked.jsonl',
  );
  await Promise.all([
    writeInto({
      path: join(
        copy.root,
        'sysroot/bin/rustc',
      ),
      content: 'stand-in',
    },),
    writeInto({
      path: join(
        copy.root,
        'sysroot/lib/stand-in.so',
      ),
      content: 'stand-in',
    },),
    writeStandIns({
      folder: programs,
      record,
      bodies: standInsFor({
        status,
        ...(base === undefined ? {} : { base, }),
      },),
    },),
  ],);
  /**
   How the command ended.
   */
  const ended = await startIn({
    repository: copy.root,
    script: 'bin/test-container.ts',
    args: options,
    programs,
  },);
  return {
    copy,
    record,
    ended,
  };
}

/**
 The one evidence folder of a copy.

 @param root - root of the copy

 @returns the folder

 @example
 ```ts
 const evidence = await evidenceOf(copy.root);
 ```
 */
export async function evidenceOf(root: string,): Promise<string> {
  /**
   Folder of all evidence folders.
   */
  const verification = join(
    root,
    SCANNER,
    'target/verification',
  );
  /**
   The evidence folders, of which there must be one.
   */
  const [name = '', ...others] = await readdir(verification,);
  assert.notEqual(
    name,
    '',
  );
  assert.deepEqual(
    others,
    [],
  );
  return join(
    verification,
    name,
  );
}

/**
 The manifest of an evidence folder.

 @param evidence - evidence folder

 @returns the manifest

 @example
 ```ts
 const manifest = await manifestOf(evidence);
 ```
 */
export async function manifestOf(evidence: string,): Promise<Manifest> {
  /**
   The parsed manifest text.
   */
  const parsed: unknown = JSON.parse(await readFile(
    join(
      evidence,
      'manifest.json',
    ),
    'utf8',
  ),);
  assert.ok(
    isManifest(parsed,),
    'manifest.json has the manifest shape',
  );
  return parsed;
}

/**
 Whether a parsed value has every field a manifest holds.

 @param value - parsed `manifest.json`

 @returns whether it is a manifest

 @example
 ```ts
 isManifest(JSON.parse(text));
 ```
 */
function isManifest(value: unknown,): value is Manifest {
  if ((typeof value) !== 'object') return false;
  if (value === null) return false;
  return [
    'command',
    'base',
    'baseImageId',
    'image',
    'head',
    'version',
    'sources',
    'tools',
  ]
    .every(function isHeld(field: string,): boolean {
      return field in value;
    },);
}

/**
 The exit record of an evidence folder.

 @param evidence - evidence folder

 @returns the parsed file

 @example
 ```ts
 const exit = await exitOf(evidence);
 ```
 */
export async function exitOf(evidence: string,): Promise<unknown> {
  return JSON.parse(await readFile(
    join(
      evidence,
      'exit.json',
    ),
    'utf8',
  ),);
}

// Command execution and Cargo metadata reading for `fetch-ghostty-offline-inputs.ts`.

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  readFile,
  stat,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  pinnedGhosttyCommit,
} from './ghostty-offline-inputs.ts';

/**
 Module specifier of the crate holding Ghostty's build script.
 */
const ghosttyCrateName = 'libghostty-vt-sys';

/**
 Command-line slot of the cargo metadata format version.
 */
const metadataFormatVersion = '1';

/**
 Whether a path exists without throwing when it is absent.

 @param path - path to check

 @returns true when the path exists

 @internal
 */
export async function pathExists(path: string,): Promise<boolean> {
  return (await stat(
    path,
    { throwIfNoEntry: false, },
  )) !== undefined;
}

/**
 Collects one child stream's chunks as buffers.

 @param stream - readable stream to drain

 @returns every chunk in arrival order
 */
function collectChunks(stream: NodeJS.ReadableStream,): Promise<readonly Buffer[]> {
  return Array.fromAsync(
    stream,
    function chunkBuffer(chunk: unknown,): Buffer {
      if (!Buffer.isBuffer(chunk,)) {
        throw new Error(`command output chunk is not a buffer: ${typeof chunk}`,);
      }
      return chunk;
    },
  );
}

/**
 Reads an event's values as unknown before their types are checked.

 @param event - values the close event delivered

 @returns the event values as unknown
 */
function eventParts(event: unknown[],): readonly unknown[] {
  return Array.from(
    event,
    function unknownPart(part: unknown,): unknown {
      return part;
    },
  );
}

/**
 Runs a program with inherited standard input, output and error.

 @param program - program to start

 @param args - program arguments

 @param environment - environment override, inheriting the caller's when absent

 @throws when the program ends with a non-zero status

 @internal
 */
export async function runInherited({
  program,
  args,
  environment,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly environment?: NodeJS.ProcessEnv;
},): Promise<void> {
  /**
   Child process running the program.
   */
  const child = spawn(
    program,
    [...args,],
    {
      stdio: 'inherit',
      ...(environment === undefined ? {} : { env: environment, }),
    },
  );
  /**
   Close details of the child.
   */
  const closeDetails = await once(
    child,
    'close',
  );
  /**
   Exit status reported by the child, absent when a signal ended it.
   */
  const [statusPart,] = eventParts(closeDetails,);
  if (((typeof statusPart) === 'number') && (statusPart !== 0)) {
    throw new Error(`${program} exited with status ${statusPart}`,);
  }
}

/**
 Runs a program and answers its standard output, passing standard error through.

 @param program - program to start

 @param args - program arguments

 @param environment - environment the run gets

 @returns the standard output text

 @throws when the program cannot start or ends with a non-zero status

 @internal
 */
export async function runCaptured({
  program,
  args,
  environment,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly environment?: NodeJS.ProcessEnv;
},): Promise<string> {
  /**
   Child process running the program.
   */
  const child = spawn(
    program,
    [...args,],
    {
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
      ...(environment === undefined ? {} : { env: environment, }),
    },
  );
  if (child.stdout === null) {
    throw new Error(`${program} has no output pipe`,);
  }
  /**
   Standard output chunks and close details, collected together.
   */
  const [outputChunks, closeEvent,] = await Promise.all([
    collectChunks(child.stdout,),
    once(
      child,
      'close',
    ),
  ],);
  /**
   Exit status reported by the child, absent when a signal ended it.
   */
  const [statusPart,] = eventParts(closeEvent,);
  if (((typeof statusPart) === 'number') && (statusPart !== 0)) {
    throw new Error(`${program} exited with status ${statusPart}`,);
  }
  /**
   Complete standard output.
   */
  const output: Buffer = Buffer.concat(outputChunks,);
  return output.toString('utf8',);
}

/**
 Whether a value is a plain non-array object.

 @param value - value to check

 @returns true when the value can be read as a string-keyed record
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 The commit pinned by the libghostty-vt-sys crate that the lock file selects, read from the crate's build script in
 the Cargo cache.

 @returns the 40-digit commit id

 @throws when Cargo metadata names no crate or the crate has no readable manifest path

 @internal
 */
export async function lockedGhosttyCommit(): Promise<string> {
  /**
   Cargo metadata text for this crate's locked dependency graph.
   */
  const metadataText: string = await runCaptured({
    program: 'cargo',
    args: [
      'metadata',
      '--format-version',
      metadataFormatVersion,
      '--locked',
      '--offline',
    ],
  },);
  /**
   Parsed metadata document.
   */
  const metadata: unknown = JSON.parse(metadataText,);
  if (!isRecord(metadata,)) {
    throw new Error('cargo metadata did not answer an object',);
  }
  /**
   Package list of the metadata document.
   */
  const packagesValue = metadata.packages;
  if (!Array.isArray(packagesValue,)) {
    throw new Error('cargo metadata holds no packages list',);
  }
  /**
   Every listed package value.
   */
  const packages: readonly unknown[] = packagesValue;
  /**
   The libghostty-vt-sys package entry.
   */
  const crate = packages.find(
    function crateNamed(candidate: unknown,): boolean {
      return isRecord(candidate,) && (candidate.name === ghosttyCrateName);
    },
  );
  if (!isRecord(crate,)) {
    throw new Error(
      'cargo metadata lists no libghostty-vt-sys; fetch the crate with `node package/monorepo-task/core-exec/src/fetch-rust-dependencies-that-are-missing.ts package/terminal/app`.',
    );
  }
  /**
   Manifest path of the libghostty-vt-sys package.
   */
  const manifestPath = crate.manifest_path;
  if ((typeof manifestPath) !== 'string') {
    throw new Error(
      'cargo metadata lists no libghostty-vt-sys; fetch the crate with `node package/monorepo-task/core-exec/src/fetch-rust-dependencies-that-are-missing.ts package/terminal/app`.',
    );
  }
  /**
   Crate build script text.
   */
  const buildScript: string = await readFile(
    join(
      dirname(manifestPath,),
      'build.rs',
    ),
    'utf8',
  );
  return pinnedGhosttyCommit(buildScript,);
}

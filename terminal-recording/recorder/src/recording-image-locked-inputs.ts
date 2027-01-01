/**
 Locked inputs read from a checkout for the recording image build.
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  RecordingEnvironmentError,
} from './errors.ts';
import {
  isUnknownRecord,
  type UnknownRecord,
} from './unknown-record.ts';

/**
 Version of node-pty the recording image compiles from the lockfile.
 */
export const NODE_PTY_VERSION = '1.1.0';

/**
 Version of node-addon-api the recording image installs from the lockfile.
 */
export const NODE_ADDON_API_VERSION = '7.1.1';

/**
 One locked tool archive from `chromapm.lock.json`.
 */
export type LockedArtifact = {
  /**
   Archive address.
   */
  readonly url: string;
  /**
   Expected SHA-256 of the archive.
   */
  readonly sha256: string;
};

/**
 One registry tarball from `pnpm-lock.yaml`.
 */
export type LockedResolution = {
  /**
   Registry integrity string.
   */
  readonly integrity: string;
  /**
   Tarball address downloaded by the image build.
   */
  readonly tarball: string;
};

/**
 Locked inputs the recording image build passes to Podman.
 */
export type RecordingImageLockInputs = {
  /**
   Archive rows of the three locked tools.
   */
  readonly artifacts: {
    readonly node: LockedArtifact;
    readonly asciinema: LockedArtifact;
    readonly pwsh: LockedArtifact;
  };
  /**
   Rust toolchain version.
   */
  readonly rustToolchain: string;
  /**
   node-pty tarball resolution.
   */
  readonly nodePty: LockedResolution;
  /**
   node-addon-api tarball resolution.
   */
  readonly nodeAddonApi: LockedResolution;
};

/**
 Reads one UTF-8 text file from the checkout.

 @param path - absolute file path

 @returns file text

 @example
 ```ts
 const text = await readTextFile('/repo/package/terminal-recording/recorder/Containerfile');
 ```
 */
export async function readTextFile(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    throw new RecordingEnvironmentError(
      `cannot read ${path}: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Reads a text field of a JSON-like record.

 @param record - object holding the field

 @param name - field name

 @param what - description of the object for the error

 @returns the field text

 @example
 ```ts
 const version = textFieldOf({ record: { version: '1' }, name: 'version', what: 'lock' });
 ```
 */
export function textFieldOf({
  record,
  name,
  what,
}: {
  readonly record: UnknownRecord;
  readonly name: string;
  readonly what: string;
},): string {
  /**
   Field value before narrowing.
   */
  const value = record[name];
  if (((typeof value) !== 'string') || (value.length === 0)) {
    throw new RecordingEnvironmentError(
      `${what} has no non-empty ${name} string`,
    );
  }
  return value;
}

/**
 Reads an object field of a JSON-like record.

 @param record - object holding the field

 @param name - field name

 @param what - description of the object for the error

 @returns the field object

 @example
 ```ts
 const tools = recordFieldOf({ record: lock, name: 'tools', what: 'lock' });
 ```
 */
export function recordFieldOf({
  record,
  name,
  what,
}: {
  readonly record: UnknownRecord;
  readonly name: string;
  readonly what: string;
},): UnknownRecord {
  /**
   Field value before narrowing.
   */
  const value = record[name];
  if (!isUnknownRecord(value,)) {
    throw new RecordingEnvironmentError(
      `${what} has no ${name} object`,
    );
  }
  return value;
}

/**
 Reads and parses `chromapm.lock.json`.

 @param repositoryRoot - checkout root holding the lock

 @returns parsed lock document

 @example
 ```ts
 const chart = await readLockDocument('/repo');
 ```
 */
export async function readLockDocument(repositoryRoot: string,): Promise<UnknownRecord> {
  /**
   Lock file path inside the checkout.
   */
  const lockPath = join(
    repositoryRoot,
    'chromapm.lock.json',
  );
  /**
   Raw lock text.
   */
  const text = await readTextFile(lockPath,);
  try {
    /**
     Parsed lock value before narrowing.
     */
    const parsed: unknown = JSON.parse(text,);
    if (!isUnknownRecord(parsed,)) {
      throw new RecordingEnvironmentError(
        `${lockPath} is not a JSON object`,
      );
    }
    return parsed;
  }
  catch (error) {
    if (error instanceof RecordingEnvironmentError)
      throw error;
    throw new RecordingEnvironmentError(
      `${lockPath} is not JSON: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Reads one locked linux-x64 archive of a tool from the lock document.

 @param chart - parsed `chromapm.lock.json`

 @param tool - tool name such as `node`

 @returns archive URL and SHA-256 from the lock

 @example
 ```ts
 const nodeArtifact = lockedArtifactOf({ chart, tool: 'node' });
 ```
 */
export function lockedArtifactOf({
  chart,
  tool,
}: {
  readonly chart: UnknownRecord;
  readonly tool: string;
},): LockedArtifact {
  /**
   Tools section of the lock.
   */
  const tools = recordFieldOf({
    record: chart,
    name: 'tools',
    what: 'chromapm.lock.json',
  },);
  /**
   One tool entry of the lock.
   */
  const toolRecord = recordFieldOf({
    record: tools,
    name: tool,
    what: 'chromapm.lock.json tools',
  },);
  /**
   Artifacts section of that tool.
   */
  const artifacts = recordFieldOf({
    record: toolRecord,
    name: 'artifacts',
    what: `chromapm.lock.json tools.${tool}`,
  },);
  /**
   Linux x64 artifact row.
   */
  const linux = recordFieldOf({
    record: artifacts,
    name: 'linux-x64',
    what: `chromapm.lock.json tools.${tool}.artifacts`,
  },);
  return {
    url: textFieldOf({
      record: linux,
      name: 'url',
      what: `chromapm.lock.json tools.${tool}.artifacts.linux-x64`,
    },),
    sha256: textFieldOf({
      record: linux,
      name: 'sha256',
      what: `chromapm.lock.json tools.${tool}.artifacts.linux-x64`,
    },),
  };
}

/**
 Reads the locked Rust toolchain version from the lock document.

 @param chart - parsed `chromapm.lock.json`

 @returns the version string the Containerfile installs

 @example
 ```ts
 const rust = lockedRustToolchainOf(chart);
 ```
 */
export function lockedRustToolchainOf(chart: UnknownRecord,): string {
  /**
   Tools section of the lock.
   */
  const tools = recordFieldOf({
    record: chart,
    name: 'tools',
    what: 'chromapm.lock.json',
  },);
  /**
   Rust tool entry.
   */
  const rust = recordFieldOf({
    record: tools,
    name: 'rust',
    what: 'chromapm.lock.json tools',
  },);
  return textFieldOf({
    record: rust,
    name: 'version',
    what: 'chromapm.lock.json tools.rust',
  },);
}

/**
 Reads one registry resolution from `pnpm-lock.yaml`.

 @param lockText - text of `pnpm-lock.yaml`

 @param name - package name

 @param version - locked package version

 @returns integrity and tarball URL the image build passes to the Containerfile

 @example
 ```ts
 const nodePty = pnpmResolutionOf({ lockText, name: 'node-pty', version: '1.1.0' });
 ```
 */
export function pnpmResolutionOf({
  lockText,
  name,
  version,
}: {
  readonly lockText: string;
  readonly name: string;
  readonly version: string;
},): LockedResolution {
  /**
   Entry marker in the lockfile text.
   */
  const marker = `  ${name}@${version}:`;
  /**
   Position of the entry marker.
   */
  const start = lockText.indexOf(marker,);
  if (start === (-1)) {
    throw new RecordingEnvironmentError(
      `pnpm-lock.yaml lacks ${name}@${version}`,
    );
  }
  /**
   Position of the entry's resolution line.
   */
  const lineStart = lockText.indexOf(
    'resolution:',
    start,
  );
  if (lineStart === (-1)) {
    throw new RecordingEnvironmentError(
      `pnpm-lock.yaml entry ${name}@${version} has no resolution line`,
    );
  }
  /**
   End of the resolution line.
   */
  const lineEnd = lockText.indexOf(
    '\n',
    lineStart,
  );
  /**
   Resolution line text up to its newline.
   */
  const line = lockText.slice(
    lineStart,
    lineEnd === (-1) ? lockText.length : lineEnd,
  );
  /**
   Position of the integrity value.
   */
  const integrityStart = line.indexOf('integrity: ',);
  if (integrityStart === (-1)) {
    throw new RecordingEnvironmentError(
      `pnpm-lock.yaml entry ${name}@${version} has no integrity`,
    );
  }
  /**
   First character of the integrity value.
   */
  const integrityFrom = integrityStart + 'integrity: '.length;
  /**
   First comma after the integrity value.
   */
  const integrityComma = line.indexOf(
    ',',
    integrityFrom,
  );
  /**
   Closing brace after the integrity value.
   */
  const integrityBrace = line.indexOf(
    '}',
    integrityFrom,
  );
  /**
   End delimiter of the integrity value.
   */
  const integrityEnd = integrityComma === (-1) ? integrityBrace : integrityComma;
  if (integrityEnd === (-1)) {
    throw new RecordingEnvironmentError(
      `pnpm-lock.yaml entry ${name}@${version} has an unterminated integrity`,
    );
  }
  /**
   Unaccepted trimmed integrity value.
   */
  const rawIntegrity = line.slice(
    integrityFrom,
    integrityEnd,
  );
  /**
   Integrity text of the resolution.
   */
  const integrity = rawIntegrity.trim();
  if (integrity.length === 0) {
    throw new RecordingEnvironmentError(
      `pnpm-lock.yaml entry ${name}@${version} has an empty integrity`,
    );
  }
  /**
   Position of an explicit tarball address.
   */
  const tarballStart = line.indexOf('tarball: ',);
  /**
   First character of an explicit tarball address, or absent when the line omits it.
   */
  const tarballFrom = tarballStart === (-1)
    ? (-1)
    : tarballStart + 'tarball: '.length;
  /**
   Closing brace after an explicit tarball address.
   */
  const tarballEnd = tarballFrom === (-1)
    ? (-1)
    : line.indexOf(
      '}',
      tarballFrom,
    );
  if ((tarballFrom !== (-1)) && (tarballEnd === (-1))) {
    throw new RecordingEnvironmentError(
      `pnpm-lock.yaml entry ${name}@${version} has an unterminated tarball`,
    );
  }
  /**
   Explicit tarball address from the lock, empty when absent.
   */
  const explicitTarball = tarballFrom === (-1)
    ? ''
    : line.slice(
      tarballFrom,
      tarballEnd,
    )
      .trim();
  /**
   Unscoped package file name after the last slash.
   */
  const shortName = name.slice(name.lastIndexOf('/',) + 1,);
  /**
   Default registry address for a lock entry that omits its tarball.
   */
  const defaultTarball = `https://registry.npmjs.org/${name}/-/${shortName}-${version}.tgz`;
  return {
    integrity,
    tarball: explicitTarball === '' ? defaultTarball : explicitTarball,
  };
}

/**
 Reads all locked inputs of one checkout's recording image build.

 @param repositoryRoot - checkout root holding both lock files

 @returns artifact rows, Rust toolchain version and tarball resolutions

 @example
 ```ts
 const inputs = await readRecordingImageLockInputs('/repo');
 ```
 */
export async function readRecordingImageLockInputs(
  repositoryRoot: string,
): Promise<RecordingImageLockInputs> {
  /**
   Parsed `chromapm.lock.json`.
   */
  const chart = await readLockDocument(repositoryRoot,);
  /**
   Text of `pnpm-lock.yaml`.
   */
  const lockText = await readTextFile(join(
    repositoryRoot,
    'pnpm-lock.yaml',
  ),);
  return {
    artifacts: {
      node: lockedArtifactOf({
        chart,
        tool: 'node',
      },),
      asciinema: lockedArtifactOf({
        chart,
        tool: 'asciinema',
      },),
      pwsh: lockedArtifactOf({
        chart,
        tool: 'pwsh',
      },),
    },
    rustToolchain: lockedRustToolchainOf(chart,),
    nodePty: pnpmResolutionOf({
      lockText,
      name: 'node-pty',
      version: NODE_PTY_VERSION,
    },),
    nodeAddonApi: pnpmResolutionOf({
      lockText,
      name: 'node-addon-api',
      version: NODE_ADDON_API_VERSION,
    },),
  };
}

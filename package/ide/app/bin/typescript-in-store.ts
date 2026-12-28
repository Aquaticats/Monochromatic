// The tsrs TypeScript compiler a disposable project copies out of the workspace's shared package store.
// What: the store directories of tsrs and of its platform binary, read from the store's own shape.
// Why: the workspace keeps one global virtual store whose folders carry the version and a content hash, so a path and a
//      version written into a check go stale silently: the copy fails or copies nothing, and the check reports the
//      harness with the same weight as the behaviour it measures.
import {
  readFile,
  readdir
} from 'node:fs/promises';
import { join } from 'node:path';
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';

/**
 What: the installed version of one workspace package.
 Why: the shared virtual store accumulates one version folder per installation on this account, including other
      worktrees' releases, so the workspace's installed manifest decides which version its checks copy.

 
 @returns the version from the workspace's node_modules/<name>/package.json
 
 @throws when the manifest is unreadable or names no version

 @param name - the package name as its manifest spells it

 @internal
 */
async function workspaceVersionOf(name: string): Promise<string> {
  /**
   The workspace's installed package manifest.
   */
  const manifest = join(
    import.meta.dirname,
    '..',
    '..',
    '..',
    '..',
    'node_modules',
    name,
    'package.json'
  );
  /**
   The manifest decoded as an object whose version is checked next.
   */
  const parsed = parseJsonAs({
    text: await readFile(
      manifest,
      'utf8'
    ),
    guard: isJsonObject
  });
  if (((typeof parsed.version) !== 'string') || (parsed.version === '')) {
    throw new Error(`cannot read the ${name} version from ${manifest}`);
  }
  return parsed.version;
}

/**
 What: the store directories holding tsrs and its platform binary.
 Why: the shared store is the only copy the check may point a disposable project at, and only the store knows which
      version and which content hash it holds.

 
 @returns the directory of each package, as the store holds it
 
 @throws when the store holds no such package or requested version, or more than one content of one
 
 @param store - the store directory of the workspace
 
 @param version - the installed version to copy; absent reads the workspace's installed manifest
 
 @internal
 */
export async function typescriptInStore({
  store,
  version
}: {
  readonly store: string;
  readonly version?: string
}): Promise<{
  readonly compiler: string;
  readonly platformBinary: string
}> {
  /**
   The version whose directories are copied.
   */
  const wanted = version ?? await workspaceVersionOf('tsrs');
  return {
    compiler: (await packageInStore({
      store,
      name: 'tsrs',
      version: wanted
    })),
    platformBinary: (await packageInStore({
      store,
      name: '@tsrs/linux-x64-gnu',
      version: wanted
    })),
  };
}

/**
 What: the store directories holding the TypeScript compiler and its platform binary.
 Why: tsrs 7.1.0 does not install typings, while the TypeScript compiler performs automatic type acquisition, so the
      confinement check copies it to observe acquisition when the sandbox is off.

 
 @returns the directory of each package, as the store holds it
 
 @throws when the store holds no such package or requested version, or more than one content of one

 @param store - the store directory of the workspace

 @param version - the installed version to copy; absent reads the workspace's installed manifest

 @internal
 */
export async function typescriptCompilerInStore({
  store,
  version
}: {
  readonly store: string;
  readonly version?: string
}): Promise<{
  readonly compiler: string;
  readonly platformBinary: string
}> {
  /**
   The version whose directories are copied.
   */
  const wanted = version ?? await workspaceVersionOf('typescript');
  return {
    compiler: (await packageInStore({
      store,
      name: 'typescript',
      version: wanted
    })),
    platformBinary: (await packageInStore({
      store,
      name: '@typescript/typescript-linux-x64',
      version: wanted
    })),
  };
}

/**
 What: the directory of one installed package in the shared store.
 Why: the store nests a package below its name, its version, and a content hash, so every check that copies one has to
      walk the same three steps and say what it found when a step holds something else.

 
 @returns the package's own directory inside the store
 
 @throws when the requested version or its content is absent, or more than one content hash exists

 @example A store holding one compiler version

 ```ts
 packageInStore({ store: '~/.local/share/pnpm/store/v11/links', name: 'tsrs', version: '7.1.0' });
 ```
 
 @param store - the store directory and the package name as a manifest spells it
 
 @param name - The name field of the options.
 
 @param version - The version field of the options.
 */
async function packageInStore({
  store,
  name,
  version
}: {
  readonly store: string;
  readonly name: string;
  readonly version: string
}): Promise<string> {
/**
   An unscoped package sits below the store's own `@` folder; a scoped one below its scope.
   */
  const holder = name.startsWith('@') ? join(
    store,
    name
  ) : join(
    store,
    '@',
    name
  );
  /**
   The versions value.
   */
  const versions = (await entries(holder));
  if (versions.length === 0) {
    throw new Error(`the store ${store} holds no versions of ${name}`);
  }
  if (!versions.includes(version)) {
    throw new Error(`the store ${store} holds no version ${version} of ${name}; it holds: ${versions.join(', ')}`);
  }
  /**
   The contents value.
   */
  const contents = (await entriesOf({
    directory: join(
      holder,
      version
    ),
    store,
    name,
    step: 'content'
  }));
  return join(
    holder,
    version,
    contents[0] ?? '',
    'node_modules',
    name
  );
}

/**
 What: the single entry a store step holds.
 Why: a check that picks one of several would measure another version than the workspace uses, and a check that finds
      none has nothing to copy, so both are errors that name the step and what the store holds instead.

 
 @returns the one entry the directory holds
 
 @throws when the directory holds no entry or more than one
 
 @param directory - the directory to read, the store and package it belongs to, and the step's name
 
 @param store - The store field of the options.
 
 @param name - The name field of the options.
 
 @param step - The step field of the options.
 */
async function entriesOf({
  directory,
  store,
  name,
  step
}: {
  readonly directory: string;
  readonly store: string;
  readonly name: string;
  readonly step: string
}): Promise< string[] > {
  /**
   The entries the directory holds.
   */
  const held = await entries(directory);
  if (held.length !== 1) {
    /**
     The found value.
     */
    const found = held.length === 0 ? 'no ' : `${held.length} `;
    /**
     The shown value.
     */
    const shown = held.length === 0 ? '' : `: ${held.join(', ')}`;
    throw new Error(`the store ${store} holds ${found}${step}s of ${name}${shown}`);
  }
  return held;
}

/**
 What: the entries a store directory holds, sorted, or none when it does not exist.
 Why: the shared store holds one version folder per installation on the account, so a version directory is listed
      before the workspace's version is picked from it; the content hash step still needs exactly one entry.

 
 @returns the sorted entries, empty when the directory is missing

 @throws when the directory cannot be read for another reason

 @param directory - the directory to read
 */
async function entries(directory: string): Promise< string[] > {
  try {
    return (await readdir(directory))
      .toSorted();
  } catch (error) {
    // A missing step is the store not holding the package; anything else is a real failure.
    if (!((Error.isError(error,)) && ('code' in error)
      && (error.code === 'ENOENT'))) throw error;
    return [];
  }
}

/**
 Disposable checkout fixtures for the environment launcher unit tests.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

//region Writing

/**
 Writes a structurally valid Git directory so root discovery accepts the folder.

 @param dir - directory that becomes the checkout root

 @example
 ```ts
 await writeGitMarker({ dir: root });
 ```
 */
export async function writeGitMarker(
  { dir, }: { readonly dir: string; },
): Promise<void> {
  await mkdir(
    join(
      dir,
      '.git',
      'objects',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      dir,
      '.git',
      'refs',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      dir,
      '.git',
      'HEAD',
    ),
    'ref: refs/heads/main\n',
    'utf8',
  );
}

/**
 Writes a JSON declaration file under a checkout with owner-only write mode.

 @param root - checkout root holding the file

 @param relativePath - checkout-relative path of the JSON file

 @param value - JSON value written to the file

 @example
 ```ts
 await writeJsonFile({ root, relativePath: '.cache/chromapm.env.json', value: {} });
 ```
 */
export async function writeJsonFile(
  {
    root,
    relativePath,
    value,
  }: {
    readonly root: string;
    readonly relativePath: string;
    readonly value: unknown;
  },
): Promise<void> {
  /**
   Absolute path of the JSON file.
   */
  const path = join(
    root,
    relativePath,
  );
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    `${JSON.stringify(
      value,
      null,
      2,
    )}\n`,
    {
      encoding: 'utf8',
      mode: 0o644,
    },
  );
}

/**
 Writes the committed repository declaration for a fixture.

 @param root - checkout root holding the declaration

 @param pathEntries - checkout-relative `PATH` entries

 @param variables - root variables declared for the fixture

 @example
 ```ts
 await writeRepositoryDeclaration({ root, pathEntries: ['.cache/bin'], variables: {} });
 ```
 */
export async function writeRepositoryDeclaration(
  {
    root,
    pathEntries,
    variables,
  }: {
    readonly root: string;
    readonly pathEntries: readonly string[];
    readonly variables: Readonly<Record<string, string>>;
  },
): Promise<void> {
  await writeJsonFile({
    root,
    relativePath: 'package/environment/launcher/repository-declaration.json',
    value: {
      pathEntries,
      variables,
    },
  },);
}

//endregion Writing

/**
 The smallest artifact set that lets the IDE's `build.rs` finish `cargo check` on a fresh runner.

 `build.rs` embeds `target/debug/runtime/manifest.json`, every file the manifest lists and
 `target/crate-licenses.json`. The package's `runtime` and `notices` tasks build the real Helix grammars and the real
 crate license list in containers; the closure rule only runs `cargo check`, so this preparation writes a clearly
 labelled placeholder set instead on a GitHub Actions runner, without changing `build.rs` or replacing artifacts that
 are already present. `target/crate-licenses.json` is shared by debug and release builds, so a developer machine never
 gets the empty placeholder list: without `GITHUB_ACTIONS=true` the preparation writes nothing and fails, naming the
 two real tasks.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { pathExists, } from './chromapm-lock-fetch.ts';
import {
  requirePreparationCommand,
  type PreparationCommandRunner,
} from './rust-closure-preparation-command.ts';
import { readPinnedHelixRevision, } from './rust-closure-preparation-repository.ts';

//region The placeholder files

/**
 Name of the stand-in grammar the placeholder manifest lists; it is plain enough for `build.rs` and clearly not a
 Helix grammar id.
 */
const PLACEHOLDER_GRAMMAR_NAME = 'closure-check-placeholder';

/**
 Header of the placeholder notice files, stating what these artifacts are and are not.
 */
const PLACEHOLDER_NOTICE_HEADER = 'Placeholder artifact written by prepare-rust-closure-packages for the closure rule\'s `cargo check`.\n'
  + 'It is not the Helix runtime, a tree-sitter grammar or a crate license list; the package\'s runtime and notices tasks write the real ones.\n';

/**
 C source compiled into the placeholder shared object, so the file the manifest lists really is a shared library.
 */
const PLACEHOLDER_C_SOURCE = 'void monochromatic_closure_check_placeholder(void) {}\n';

/**
 JSON text of the placeholder crate-license list, shaped as `src/runtime/crate_licenses.rs` deserializes it.
 */
const PLACEHOLDER_CRATE_LICENSES = '{\n  "licenses": []\n}\n';

//endregion The placeholder files

//region Writing the artifacts

/**
 Writes the placeholder runtime and crate-license artifacts on a GitHub Actions runner when the two files the linter
 requires are absent.

 @param folder - Package folder relative to the repository root

 @param packageFolder - Absolute IDE package folder

 @param run - Command runner

 @param githubActions - Whether `GITHUB_ACTIONS` is `true`, the only case that writes placeholders

 @returns A sentence naming what was written or that the artifacts already existed

 @throws When not on a GitHub Actions runner, `cc` fails, produces no shared object, or the pinned Helix revision
   cannot be read

 @example
 ```ts
 await prepareIdeRuntimeArtifacts({ folder: 'package/ide/app', packageFolder: '/repo/package/ide/app', run, githubActions: true, });
 ```
 */
export async function prepareIdeRuntimeArtifacts({
  folder,
  packageFolder,
  run,
  githubActions,
}: {
  readonly folder: string;
  readonly packageFolder: string;
  readonly run: PreparationCommandRunner;
  readonly githubActions: boolean;
},): Promise<string> {
  if (!githubActions) {
    throw new Error(`Preparing ${folder}: the placeholder IDE runtime and crate-license artifacts are written only on a GitHub Actions runner (GITHUB_ACTIONS=true), because target/crate-licenses.json is shared by debug and release builds and a release on a developer machine must not carry an empty license list; run the package's runtime and notices tasks (//${folder}:runtime and //${folder}:notices) instead, which write the real artifacts.`,);
  }
  /**
   The target directory the package's tasks share.
   */
  const targetDirectory = join(
    packageFolder,
    'target',
  );
  /**
   The runtime directory `build.rs` embeds.
   */
  const runtimeDirectory = join(
    targetDirectory,
    'debug',
    'runtime',
  );
  /**
   The manifest the linter checks for and `build.rs` reads.
   */
  const manifestPath = join(
    runtimeDirectory,
    'manifest.json',
  );
  /**
   The crate license list `build.rs` embeds.
   */
  const crateLicensesPath = join(
    targetDirectory,
    'crate-licenses.json',
  );
  if ((await pathExists(manifestPath,)) && (await pathExists(crateLicensesPath,))) {
    return 'the IDE runtime and crate-license artifacts are already present';
  }
  /**
   The directory holding the placeholder parser library.
   */
  const grammarsDirectory = join(
    runtimeDirectory,
    'grammars',
  );
  /**
   The query directory `build.rs` walks; it may be empty.
   */
  const queriesDirectory = join(
    runtimeDirectory,
    'queries',
  );
  /**
   The notice directory for the listed placeholder grammar.
   */
  const grammarLicenseDirectory = join(
    runtimeDirectory,
    'licenses',
    PLACEHOLDER_GRAMMAR_NAME,
  );
  await Promise.all([
    mkdir(
      grammarsDirectory,
      { recursive: true, },
    ),
    mkdir(
      queriesDirectory,
      { recursive: true, },
    ),
    mkdir(
      grammarLicenseDirectory,
      { recursive: true, },
    ),
  ],);
  /**
   Path of the shared object the manifest names.
   */
  const grammarLibraryPath = join(
    grammarsDirectory,
    `${PLACEHOLDER_GRAMMAR_NAME}.so`,
  );
  await requirePreparationCommand({
    folder,
    run,
    command: {
      file: 'cc',
      args: [
        '-shared',
        '-fPIC',
        '-x',
        'c',
        '-',
        '-o',
        grammarLibraryPath,
      ],
      cwd: packageFolder,
      input: PLACEHOLDER_C_SOURCE,
    },
  },);
  if (!(await pathExists(grammarLibraryPath,))) {
    throw new Error(`Preparing ${folder}: cc ended with status 0 but wrote no ${grammarLibraryPath}.`,);
  }
  /**
   Revision of the Helix runtime the IDE pins.
   */
  const helixRevision = await readPinnedHelixRevision(packageFolder,);
  /**
   The manifest `build.rs` parses.
   */
  const manifestJson = JSON.stringify(
    {
      helixRevision,
      grammars: [`${PLACEHOLDER_GRAMMAR_NAME}.so`,],
    },
    null,
    2,
  );
  /**
   Manifest `build.rs` reads.
   */
  const manifestText = `${manifestJson}\n`;
  await Promise.all([
    writeFile(
      join(
        runtimeDirectory,
        'Helix-LICENSE',
      ),
      PLACEHOLDER_NOTICE_HEADER,
      'utf8',
    ),
    writeFile(
      join(
        grammarLicenseDirectory,
        'LICENSE',
      ),
      PLACEHOLDER_NOTICE_HEADER,
      'utf8',
    ),
    writeFile(
      manifestPath,
      manifestText,
      'utf8',
    ),
    writeFile(
      crateLicensesPath,
      PLACEHOLDER_CRATE_LICENSES,
      'utf8',
    ),
  ],);
  return `wrote placeholder IDE runtime and crate-license artifacts for the closure check (Helix ${helixRevision})`;
}

//endregion Writing the artifacts

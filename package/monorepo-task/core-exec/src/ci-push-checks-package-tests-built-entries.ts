/**
 Which source entry each built file of one package comes from, read from the package's rolldown configuration and its
 manifest's exports.

 A test imports a package's built file from `dist/final/node/<entry>.mjs`. The package's `rolldown.node.config.ts` names
 the input entry that becomes `<entry>.mjs`, and its manifest's `exports` names the built files users import. Both are
 read from the commit under test without running the configuration, because the check chooser runs before any install.

 When the sources cannot be told for a built file, the caller marks the importing test file as reaching everything in its
 package instead of guessing silently.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import {
  type WorkspacePackage,
  SOURCE_FOLDER,
} from './ci-push-checks-package-tests-import-paths.ts';
import { tokenizeSource, } from './import-specifier-tokenizer.ts';
import {
  BUILT_ENTRY_EXTENSION,
  inputsOfTokens,
  exportedBuiltPathsOf,
  NEUTRAL_OUTPUT_DIR,
  nodeBuildInputsOf,
  PUBLISHED_SUFFIX,
  ROLLDOWN_BROWSER_CONFIG_NAME,
  ROLLDOWN_NODE_CONFIG_NAME,
  sourcePathOf,
} from './ci-push-checks-package-tests-built-entries-config.ts';

export {
  DEFAULT_NODE_OUTPUT_DIR,
  NEUTRAL_OUTPUT_DIR,
  ROLLDOWN_BROWSER_CONFIG_NAME,
  ROLLDOWN_NODE_CONFIG_NAME,
} from './ci-push-checks-package-tests-built-entries-config.ts';

//region Reading one built entry map

/**
 The source each built file of one package comes from, and whether every entry of the configuration could be read.
 */
export type BuiltEntrySources = {
  /**
   Each built file's repository-relative path mapped to its repository-relative source file.
   */
  readonly sources: ReadonlyMap<string, string>;
  /**
   Whether the configuration named every input as a literal path and its output folder as a literal path, so a built
   import missing from {@link sources} cannot be told.
   */
  readonly complete: boolean;
};

/**
 The source each built file of one package comes from, read from its rolldown configuration and manifest exports.

 @param folder - the package folder

 @param configText - the text of `rolldown.node.config.ts`, empty when the tree has none

 @param browserConfigText - the text of `rolldown.browser.config.ts`, empty when the tree has none

 @param workspacePackage - the package's manifest, absent when its manifest could not be read

 @returns the built file sources and whether every entry could be read

 @example
 ```ts
 builtEntrySourcesOfPackage({
   folder: 'package/a/core',
   configText: "nodeConfig({ input: ['./src/index.ts'] })",
   workspacePackage,
 });
 ```
 */
export function builtEntrySourcesOfPackage({
  folder,
  configText,
  browserConfigText = '',
  workspacePackage,
}: {
  readonly folder: string;
  readonly configText: string;
  readonly browserConfigText?: string;
  readonly workspacePackage?: WorkspacePackage;
}): BuiltEntrySources {
  /**
   The inputs and output folder the configuration names.
   */
  const inputs = nodeBuildInputsOf({
    folder,
    configText,
  },);
  /**
   The sources found so far, by repository-relative built path.
   */
  const sources = new Map<string, string>();
  for (const entry of inputs.entries) {
    /**
     The source path the entry names.
     */
    const sourceAbsence = sourcePathOf({
      folder,
      source: entry.source,
    },);
    if (!sourceAbsence.present) return {
      sources,
      complete: false,
    };
    /**
     The source path inside the package.
     */
    const source = sourceAbsence.value;
    if (!source.startsWith(`${folder}/${SOURCE_FOLDER}/`,)) return {
      sources,
      complete: false,
    };
    /**
     The built file path.
     */
    const built = posix.normalize(posix.join(
      inputs.outputDir,
      `${entry.name}${BUILT_ENTRY_EXTENSION}`,
    ),);
    sources.set(
      built,
      source,
    );
    // A command's published copy is emitted beside its ordinary built file from the same source entry, and its
    // declaration file names the same source in a manifest's types condition.
    if (built.endsWith(BUILT_ENTRY_EXTENSION,)) {
      /**
       The built file path without its code extension.
       */
      const stem = built.slice(
        0,
        -BUILT_ENTRY_EXTENSION.length
      );
      sources.set(
        `${stem}${PUBLISHED_SUFFIX}`,
        source
      );
      sources.set(
        `${stem}.d.mts`,
        source
      );
    }
  }
  // A neutral browser build writes its entries under dist/final/neutral from its own configuration.
  if (browserConfigText.trim() !== '') {
    /**
     The browser configuration's tokens.
     */
    const browserTokens = tokenizeSource({ sourceText: browserConfigText, },);
    /**
     The inputs the browser configuration names.
     */
    const browserInputs = inputsOfTokens({ tokens: browserTokens, },);
    if (!browserInputs.complete) return {
      sources,
      complete: false,
    };
    for (const entry of browserInputs.entries) {
      /**
       The source path the entry names.
       */
      const sourceAbsence = sourcePathOf({
        folder,
        source: entry.source,
      },);
      if (!sourceAbsence.present) return {
        sources,
        complete: false,
      };
      /**
       The source path inside the package.
       */
      const source = sourceAbsence.value;
      if (!source.startsWith(`${folder}/${SOURCE_FOLDER}/`,)) return {
        sources,
        complete: false,
      };
      /**
       The built neutral file path.
       */
      const built = posix.normalize(posix.join(
        folder,
        NEUTRAL_OUTPUT_DIR,
        `${entry.name}${BUILT_ENTRY_EXTENSION}`,
      ),);
      sources.set(
        built,
        source,
      );
      if (built.endsWith(BUILT_ENTRY_EXTENSION,)) {
        sources.set(
          `${built.slice(
            0,
            -BUILT_ENTRY_EXTENSION.length,
          )}.d.mts`,
          source,
        );
      }
    }
  }
  // A manifest export names the built files users import; when the configuration names none, one of them cannot be
  // placed by a matching source entry of the package.
  if ((inputs.entries
    .length
    === 0) && (workspacePackage !== undefined)) {
    /**
     The built paths the manifest exports.
     */
    const exported = exportedBuiltPathsOf({ workspacePackage, },);
    if (exported.length > 0) return {
      sources,
      complete: false,
    };
  }
  return {
    sources,
    complete: inputs.complete,
  };
}

//endregion Reading one built entry map

/**
 The literal inputs and output folder of one package's Node and neutral rolldown configurations.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import { tokenizeSource, } from './import-specifier-tokenizer.ts';
import type { WorkspacePackage, } from './ci-push-checks-package-tests-import-paths.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The configuration file of a package's Node build.
 */
export const ROLLDOWN_NODE_CONFIG_NAME = 'rolldown.node.config.ts';

/**
 The configuration file of a package's neutral browser build.
 */
export const ROLLDOWN_BROWSER_CONFIG_NAME = 'rolldown.browser.config.ts';

/**
 The output folder a Node build writes to when its configuration names none.
 */
export const DEFAULT_NODE_OUTPUT_DIR = 'dist/final/node';

/**
 The output folder a neutral browser build writes to.
 */
export const NEUTRAL_OUTPUT_DIR = 'dist/final/neutral';

/**
 The built code extension every entry carries.
 */
export const BUILT_ENTRY_EXTENSION = '.mjs';

/**
 The published copy of a command entry beside its ordinary built file.
 */
export const PUBLISHED_SUFFIX = '.published.mjs';

/**
 The default input a Node build uses when its configuration names none.
 */
const DEFAULT_INPUT = './src/index.ts';

/**
 The token offset from a property name to the first token after its colon and first value token.
 */
const TOKEN_OFFSET_AFTER_PROPERTY_NAME = 3;

//endregion Constants

//region Parsing one configuration

/**
 One parsed Node build configuration: its source entries and its output folder.
 */
type NodeBuildInputs = {
  readonly entries: readonly {
    readonly name: string;
    readonly source: string
  }[];
  readonly outputDir: string;
  readonly complete: boolean;
};

/**
 The token stream of one configuration file.
 */
type ConfigTokens = ReturnType<typeof tokenizeSource>;

/**
 The source entry name of a source path: its base name without its code extension.

 @param source - the input path as the configuration writes it

 @returns the built entry name without `.mjs`

 @example
 ```ts
 entryNameOf('./src/index.ts'); // 'index'
 ```
 */
function entryNameOf(source: string,): string {
  /**
   The source's base name.
   */
  const base = posix.basename(source,);
  /**
   Where the extension starts.
   */
  const dotAt = base.lastIndexOf('.',);
  return dotAt <= 0 ? base : base.slice(
    0,
    dotAt,
  );
}

/**
 Normalizes one configured input path to a repository-relative source path.

 @param folder - the package folder

 @param source - the input path as the configuration writes it

 @returns the repository-relative source path, or nothing for an absolute or escaping path

 @example
 ```ts
 sourcePathOf({ folder: 'package/a/core', source: './src/index.ts' }); // 'package/a/core/src/index.ts'
 ```
 */
export function sourcePathOf({
  folder,
  source,
}: {
  readonly folder: string;
  readonly source: string;
}): Absence<string> {
  if (source.startsWith('/',) || source.startsWith('..',)) return NOTHING_FOUND;
  /**
   The joined path inside the package.
   */
  const joined = posix.normalize(posix.join(
    folder,
    source,
  ),);
  return joined.startsWith(`${folder}/`,) ? present(joined,) : NOTHING_FOUND;
}

/**
 The output folder one configuration names, or a not-complete answer when it is not a literal path or leaves the
 package.

 @param folder - the package folder

 @param tokens - the configuration's tokens

 @returns the repository-relative output folder and whether a literal was found
 */
function outputDirOfTokens({
  folder,
  tokens,
}: {
  readonly folder: string;
  readonly tokens: ConfigTokens;
}): {
  readonly folder: string;
  readonly complete: boolean;
} {
  for (let at = 0; at < (tokens.length - 1); at += 1) {
    /**
     The token under the scan.
     */
    const token = tokens[at];
    /**
     The token after it.
     */
    const next = tokens[at + 1];
    if ((token?.kind !== 'identifier') || (token.text !== 'outputDir')
      || (next?.kind !== 'punctuation')
      || (next.text !== ':')) continue;
    /**
     The value token after the colon.
     */
    const valueToken = tokens[at + 2];
    if (valueToken?.kind !== 'string') return {
      folder: '',
      complete: false,
    };
    /**
     The normalized output folder.
     */
    const joined = posix.normalize(posix.join(
      folder,
      valueToken.text,
    ),);
    if ((!joined.startsWith(`${folder}/`,)) || joined.includes('..',)) return {
      folder: '',
      complete: false,
    };
    return {
      folder: joined,
      complete: true,
    };
  }
  return {
    folder: `${folder}/${DEFAULT_NODE_OUTPUT_DIR}`,
    complete: true,
  };
}

/**
 The input entries one configuration names, or none and `complete: false` when its input is not a literal array or
 object of string paths.

 @param tokens - the configuration's tokens

 @returns the parsed entries and whether they could be read

 @example
 ```ts
 inputsOfTokens({ tokens: tokenizeSource({ sourceText: "input: ['./src/index.ts']" }) });
 ```
 */
export function inputsOfTokens({
  tokens,
}: {
  readonly tokens: ConfigTokens;
}): {
  readonly entries: readonly {
    readonly name: string;
    readonly source: string
  }[];
  readonly complete: boolean;
} {
  /**
   Where an `input:` or `entries:` property starts, or -1 when the configuration names none.
   */
  const inputAt = tokens.findIndex(function isInputAt(
    token,
    at,
  ) {
    /**
     The token after the candidate property name.
     */
    const next = tokens[at + 1];
    return (token.kind === 'identifier')
      && ((token.text === 'input') || (token.text === 'entries'))
      && (next?.kind === 'punctuation')
      && (next.text === ':');
  },);
  if (inputAt === (-1)) return {
    entries: [{
      name: entryNameOf(DEFAULT_INPUT,),
      source: DEFAULT_INPUT,
    },],
    complete: true,
  };
  /**
   The token that starts the input value.
   */
  const start = tokens[inputAt + (TOKEN_OFFSET_AFTER_PROPERTY_NAME - 1)];
  if ((start?.kind === 'punctuation') && (start.text === '[')) {
    /**
     The string paths found in the array.
     */
    const items: string[] = [];
    for (let at = inputAt + TOKEN_OFFSET_AFTER_PROPERTY_NAME; at < tokens.length; at += 1) {
      /**
       The token in the array.
       */
      const token = tokens[at];
      if (token === undefined) return {
        entries: [],
        complete: false,
      };
      if ((token.kind === 'punctuation') && (token.text === ']')) return {
        entries: items.map(function entryOf(item: string,) {
          return {
            name: entryNameOf(item,),
            source: item,
          };
        },),
        complete: true,
      };
      if (token.kind === 'string') {
        items.push(token.text,);
        continue;
      }
      if ((token.kind === 'punctuation') && (token.text === ',')) continue;
      return {
        entries: [],
        complete: false,
      };
    }
    return {
      entries: [],
      complete: false,
    };
  }
  if ((start?.kind === 'punctuation') && (start.text === '{')) {
    /**
     The named entries found in the object.
     */
    const entries: {
      readonly name: string;
      readonly source: string
    }[] = [];
    /**
     The next token position to read.
     */
    let at = inputAt + TOKEN_OFFSET_AFTER_PROPERTY_NAME;
    while (at < tokens.length) {
      /**
       The key token.
       */
      const keyToken = tokens[at];
      if (keyToken === undefined) return {
        entries: [],
        complete: false,
      };
      if ((keyToken.kind === 'punctuation') && (keyToken.text === '}')) return {
        entries,
        complete: true,
      };
      if ((keyToken.kind === 'punctuation') && (keyToken.text === ',')) {
        at += 1;
        continue;
      }
      if ((keyToken.kind !== 'string') && (keyToken.kind !== 'identifier')) return {
        entries: [],
        complete: false,
      };
      /**
       The colon after the key.
       */
      const colon = tokens[at + 1];
      /**
       The value after the colon.
       */
      const value = tokens[at + 2];
      if ((colon?.kind !== 'punctuation') || (colon.text !== ':')
        || (value?.kind !== 'string')) return {
          entries: [],
          complete: false,
        };
      entries.push({
        name: keyToken.text,
        source: value.text,
      },);
      at += TOKEN_OFFSET_AFTER_PROPERTY_NAME;
    }
    return {
      entries: [],
      complete: false,
    };
  }
  return {
    entries: [],
    complete: false,
  };
}

/**
 The inputs and output folder one configuration text names.

 @param folder - the package folder

 @param configText - the configuration file's text

 @returns the parsed inputs and whether both could be read

 @example
 ```ts
 nodeBuildInputsOf({ folder: 'package/a/core', configText: "nodeConfig({ input: ['./src/index.ts'] })" });
 ```
 */
export function nodeBuildInputsOf({
  folder,
  configText,
}: {
  readonly folder: string;
  readonly configText: string;
}): NodeBuildInputs {
  if (configText.trim() === '') return {
    entries: [],
    outputDir: '',
    complete: false,
  };
  /**
   The configuration's tokens.
   */
  const tokens = tokenizeSource({ sourceText: configText, },);
  /**
   The inputs the configuration names.
   */
  const inputs = inputsOfTokens({ tokens, },);
  /**
   The output folder the configuration names.
   */
  const output = outputDirOfTokens({
    folder,
    tokens,
  },);
  return {
    entries: inputs.entries,
    outputDir: output.folder,
    complete: inputs.complete && output.complete,
  };
}

/**
 The built files a manifest's `exports` names, each repository-relative.

 @param workspacePackage - the package whose manifest is read

 @returns each built file target's repository-relative path

 @example
 ```ts
 exportedBuiltPathsOf({ workspacePackage }); // ['package/a/core/dist/final/node/index.mjs']
 ```
 */
export function exportedBuiltPathsOf({
  workspacePackage,
}: {
  readonly workspacePackage: WorkspacePackage;
}): readonly string[] {
  /**
   The target strings found in the exports field.
   */
  const strings: string[] = [];
  /**
   Walks a parsed manifest value for its string targets.

   @param value - the value under the walk
   */
  function collect(value: unknown,): void {
    if ((typeof value) === 'string') {
      strings.push(value,);
      return;
    }
    if (Array.isArray(value,)) {
      for (const item of value) collect(item,);
      return;
    }
    if (((typeof value) === 'object') && (value !== null)) {
      for (const item of Object.values(value,)) collect(item,);
    }
  }
  collect(workspacePackage.manifest
    .exports,);
  /**
   The built paths among those target strings.
   */
  const built: string[] = [];
  for (const target of strings) {
    if ((!target.startsWith('./dist/',)) && (!target.startsWith('./bundle/',))) continue;
    built.push(
      posix.normalize(posix.join(
        workspacePackage.folder,
        target,
      ),),
    );
  }
  return built;
}

//endregion Parsing one configuration

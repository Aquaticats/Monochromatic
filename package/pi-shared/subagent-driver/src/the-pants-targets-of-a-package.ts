/**
 Reads the build steps a plugin package declares before it bundles, out of the execution dependencies of the bundling target in
 its committed Pants `BUILD` file.

 A package's bundle can import a file its own build writes: `package/pi-plugin/rate-limit-fallback/src/index.ts` imports
 `./pi-fallback-limits.generated.ts`, `package/pi-plugin/neuralwatt` imports the modules `generate:pi-default-limits` and the listing
 core's `generate:listing-recording` write, and `package/pi-plugin/qwen-token-plan-individual` imports the listing core's
 `src/generated/pi-owned-model-facts.generated.ts`. Every one of those files is ignored by Git, so a checkout that has never built the
 package holds none, and a bundler called on the package's own `rolldown.node.config.ts` with nothing beside it fails on an import it
 cannot resolve (issue 6792).

 Which targets those are is the package's to declare and this refresh's to read, never a list of package names kept here: the
 committed Pants targets hold the answer, in `execution_dependencies` of the target whose own command is the bundler this refresh
 repeats. Each dependency of that target that is a target of its own is a step, in the order the target names them. A dependency
 that is a file set (`:sources`, `//:gitignore`), a build output bundle or a sandbox input is not a step before the bundle.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { PiPluginBuiltFile, } from './built-files-of-the-pi-plugins.ts';
import { errorCodeOf, } from './error-code-of.ts';

//region Constants

/**
 The target whose own command is the bundler this refresh repeats, so its execution dependencies are the steps the package says
 must be there first.
 */
export const BUNDLING_TARGET_NAME = 'build.js.node';

/**
 The file a package declares its Pants targets in.
 */
const BUILD_FILE_NAME = 'BUILD';

/**
 The opening of one generated Pants target block.
 */
const ADHOC_TOOL_OPEN = 'adhoc_tool(';

/**
 The closing of one generated Pants target block, on a line of its own.
 */
const ADHOC_TOOL_CLOSE = '\n)';

/**
 The marker before a target's name.
 */
const TARGET_NAME_OPEN = 'name="';

/**
 The marker before a target's execution dependencies.
 */
const EXECUTION_DEPENDENCIES_OPEN = 'execution_dependencies=[';

/**
 The dependency target names that hold files or workspace inputs rather than a build step.
 */
const TARGET_NAMES_THAT_ARE_NOT_STEPS: ReadonlySet<string> = new Set<string>([
  'sources',
  'build_outputs',
  'gitignore',
]);

/**
 The dependency target name prefixes that hold files or sandbox inputs rather than a build step.
 */
const TARGET_NAME_PREFIXES_THAT_ARE_NOT_STEPS: readonly string[] = [
  'sandbox_',
  'workspace_sources_',
];

/**
 The code the operating system answers a path that is not there, which is a package with no committed BUILD file.
 */
const MISSING_PATH_CODE = 'ENOENT';

//endregion Constants

//region The absence of a target or a step

/**
 What reading one target block answered when the block names no target.
 */
const NO_TARGET: unique symbol = Symbol('build block names no target');

/**
 What resolving one dependency answered when the dependency names no Pants target.
 */
const NO_TARGET_ADDRESS: unique symbol = Symbol('dependency names no Pants target');

//endregion The absence of a target or a step

//region What a package declares

/**
 The steps a package declares before it bundles, or why no reader could say which they are.
 */
export type DeclaredSteps =
  | {
    /**
     The Pants target addresses the package declares, in the order the bundling target names them, with no address twice.
     */
    readonly steps: readonly string[]
  }
    | {
      /**
       Why the steps could not be read, in the words a line carries to a person.
       */
      readonly problem: string
    };

/**
 One Pants target block, as this module reads it: the target's name and the dependencies it runs before itself.
 */
type PantsTarget = {
  /**
   The target's name, as `name="..."` spells it in the BUILD file.
   */
  readonly name: string;

  /**
   The execution dependency addresses as written, in order.
   */
  readonly executionDependencies: readonly string[];
};

/**
 One dependency's fully qualified address and target name.
 */
type TargetAddressParts = {
  /**
   The fully qualified Pants address.
   */
  readonly address: string;

  /**
   The target's own name after the colon.
   */
  readonly targetName: string;
};

/**
 Reads the quoted words between two offsets of a text.

 @param text - the text to scan

 @param from - where to begin scanning

 @param to - where to stop scanning

 @returns the quoted words in order, with their quotes removed

 @example
 ```ts
 const words = quotedWordsIn({ text: '["a", "b"]', from: 1, to: 9, });
 ```
 */
function quotedWordsIn({
  text,
  from,
  to,
}: {
  readonly text: string;
  readonly from: number;
  readonly to: number;
}): readonly string[] {
  /**
   The words read so far.
   */
  const words: string[] = [];
  /**
   The state of the scan: whether it is inside a quoted word and what the word holds so far.
   */
  const state = {
    quoted: false,
    current: '',
  };
  for (let index = from; index < to; index += 1) {
    /**
     The character at this position.
     */
    const character = text[index];
    if (character === '"') {
      if (state.quoted) {
        words.push(state.current,);
        state.current = '';
      }
      state.quoted = !state.quoted;
      continue;
    }
    if (state.quoted) {
      state.current += character;
    }
  }
  return words;
}

/**
 Reads one target block's name and execution dependencies.

 @param block - the target block's text

 @returns the target's name and dependency addresses, or {@link NO_TARGET} when the block names no target

 @example
 ```ts
 const target = targetOfBlock({ block: 'adhoc_tool(\n    name="build",\n    execution_dependencies=[":sources"],\n)', });
 ```
 */
function targetOfBlock({ block, }: { readonly block: string },): PantsTarget | typeof NO_TARGET {
  /**
   Where the target's name begins.
   */
  const nameAt = block.indexOf(TARGET_NAME_OPEN,);
  if (nameAt === (-1)) {
    return NO_TARGET;
  }
  /**
   Where the target's name begins after its opening quote.
   */
  const nameStart = nameAt + TARGET_NAME_OPEN.length;
  /**
   Where the target's name ends.
   */
  const nameEnd = block.indexOf(
    '"',
    nameStart,
  );
  if (nameEnd === (-1)) {
    return NO_TARGET;
  }
  /**
   The target's name.
   */
  const name = block.slice(
    nameStart,
    nameEnd,
  );
  /**
   Where the dependency list begins.
   */
  const dependenciesAt = block.indexOf(EXECUTION_DEPENDENCIES_OPEN,);
  if (dependenciesAt === (-1)) {
    return {
      name,
      executionDependencies: [],
    };
  }
  /**
   Where the dependency list's text begins.
   */
  const dependenciesStart = dependenciesAt + EXECUTION_DEPENDENCIES_OPEN.length;
  /**
   Where the dependency list ends.
   */
  const dependenciesEnd = block.indexOf(
    ']',
    dependenciesStart,
  );
  if (dependenciesEnd === (-1)) {
    return {
      name,
      executionDependencies: [],
    };
  }
  return {
    name,
    executionDependencies: quotedWordsIn({
      text: block,
      from: dependenciesStart,
      to: dependenciesEnd,
    },),
  };
}

/**
 Reads every generated `adhoc_tool` target of a package's BUILD file.

 @param buildText - the BUILD file's text

 @returns every target block read, in the order the file declares them

 @example
 ```ts
 const targets = targetsOfBuildFile({ buildText });
 ```
 */
function targetsOfBuildFile({ buildText, }: { readonly buildText: string },): readonly PantsTarget[] {
  /**
   The targets read so far.
   */
  const targets: PantsTarget[] = [];
  /**
   Where the next target block may start.
   */
  let from = 0;
  for (;;) {
    /**
     Where this target block starts.
     */
    const open = buildText.indexOf(
      ADHOC_TOOL_OPEN,
      from,
    );
    if (open === (-1)) {
      break;
    }
    /**
     Where this target block ends.
     */
    const close = buildText.indexOf(
      ADHOC_TOOL_CLOSE,
      open,
    );
    if (close === (-1)) {
      break;
    }
    /**
     What this target block declares.
     */
    const target = targetOfBlock({
      block: buildText.slice(
        open,
        close + ADHOC_TOOL_CLOSE.length,
      ),
    },);
    if (target !== NO_TARGET) {
      targets.push(target,);
    }
    from = close + ADHOC_TOOL_CLOSE.length;
  }
  return targets;
}

/**
 Splits one dependency into its fully qualified address and the target's own name.

 @param dependency - the dependency address as the BUILD file spells it

 @param packageName - the package's folder below the checkout

 @returns the address and target name, or {@link NO_TARGET_ADDRESS} when the dependency is no target address

 @example
 ```ts
 const parts = addressPartsOf({ dependency: ':generate', packageName: 'package/x', });
 ```
 */
function addressPartsOf({
  dependency,
  packageName,
}: {
  readonly dependency: string;
  readonly packageName: string;
},): TargetAddressParts | typeof NO_TARGET_ADDRESS {
  if (dependency.startsWith(':',)) {
    /**
     The target's own name, without its leading colon.
     */
    const targetName = dependency.slice(1,);
    return {
      address: `//${packageName}:${targetName}`,
      targetName,
    };
  }
  if (!dependency.startsWith('//',)) {
    return NO_TARGET_ADDRESS;
  }
  /**
   Where the target's name begins after the package path's colon.
   */
  const colon = dependency.lastIndexOf(':',);
  if (colon === (-1)) {
    return NO_TARGET_ADDRESS;
  }
  return {
    address: dependency,
    targetName: dependency.slice(colon + 1,),
  };
}

/**
 Resolves one dependency address of a package's target to a Pants target address, when it names a target and not a file set.

 @param dependency - the dependency address as the BUILD file spells it

 @param packageName - the package's folder below the checkout

 @returns the resolved address, or {@link NO_TARGET_ADDRESS} when the dependency is not a build step

 @example
 ```ts
 const step = stepAddressOf({ dependency: ':generate.pi-fallback-limits', packageName: 'package/x', });
 ```
 */
function stepAddressOf({
  dependency,
  packageName,
}: {
  readonly dependency: string;
  readonly packageName: string;
},): string | typeof NO_TARGET_ADDRESS {
  /**
   The fully qualified address and the target's own name, or the sentinel when the dependency is no target address.
   */
  const resolved = addressPartsOf({
    dependency,
    packageName,
  },);
  if (resolved === NO_TARGET_ADDRESS) {
    return NO_TARGET_ADDRESS;
  }
  /**
   The target's own name.
   */
  const { targetName, } = resolved;
  if (TARGET_NAMES_THAT_ARE_NOT_STEPS.has(targetName,)
    || TARGET_NAME_PREFIXES_THAT_ARE_NOT_STEPS.some(function namesAnInput(prefix,) {
      return targetName.startsWith(prefix,);
    },)) {
    return NO_TARGET_ADDRESS;
  }
  return resolved.address;
}

/**
 Reads a package's BUILD file, saying whether it is absent or why it could not be read.

 @param buildFile - the package's BUILD file

 @param plugin - the package whose folder the diagnostic names

 @returns the text, that the file is absent, or why it could not be read

 @example
 ```ts
 const read = await buildTextOf({ buildFile: '/repo/package/x/BUILD', plugin, });
 ```
 */
async function buildTextOf({
  buildFile,
  plugin,
}: {
  readonly buildFile: string;
  readonly plugin: PiPluginBuiltFile;
},): Promise<
  | { readonly text: string }
    | { readonly absent: true }
    | { readonly problem: string }
  > {
  try {
    return { text: await readFile(
      buildFile,
      'utf8',
    ), };
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return { absent: true, };
    }
    return {
      problem: `could not read the Pants targets of ${plugin.name} in ${buildFile}: ${caughtValueText(error,)}`,
    };
  }
}

/**
 Reads every step a package declares before it bundles, in the order its bundling target names them.

 @param plugin - the package whose declaration is read

 @returns the Pants target addresses it declares, with no address twice, or why they could not be read

 @example
 ```ts
 const declared = await stepsDeclaredBeforeTheBundle({ plugin, });
 ```
 */
export async function stepsDeclaredBeforeTheBundle({
  plugin,
}: {
  readonly plugin: PiPluginBuiltFile;
},): Promise<DeclaredSteps> {
  /**
   The package's committed Pants target file.
   */
  const buildFile = join(
    plugin.folder,
    BUILD_FILE_NAME,
  );
  /**
   The text of the package's BUILD file, or that it is absent or unreadable.
   */
  const read = await buildTextOf({
    buildFile,
    plugin,
  },);
  if ('absent' in read) {
    return { steps: [], };
  }
  if ('problem' in read) {
    return { problem: read.problem, };
  }
  /**
   The bundling target, when the package declares one at all.
   */
  const bundling = targetsOfBuildFile({ buildText: read.text, },)
    .find(function isTheBundlingTarget(target,) {
      return target.name === BUNDLING_TARGET_NAME;
    },);
  if (bundling === undefined) {
    return { steps: [], };
  }
  /**
   The addresses read so far, which keeps a dependency named twice from being run twice.
   */
  const seen: Set<string> = new Set<string>();
  /**
   The steps this package declares before its bundle, in the order the bundling target names them.
   */
  const steps: string[] = [];
  for (const dependency of bundling.executionDependencies) {
    /**
     The target address this dependency resolves to, when it is a build step.
     */
    const address = stepAddressOf({
      dependency,
      packageName: plugin.name,
    },);
    if ((address === NO_TARGET_ADDRESS) || seen.has(address,)) {
      continue;
    }
    seen.add(address,);
    steps.push(address,);
  }
  return { steps, };
}

//endregion What a package declares

// Build the gate image of the ZFS binding package from this checkout alone.
//
// What:  assembles the build context `gate.Containerfile` reads: the two
//        chromapm.lock.json binaries (file-enforcer and monochromatic-lint,
//        fetched and checked against the lock's sha256), the crate under
//        deps/subject and its fuzz sidecar under deps/sidecar, and then builds
//        the image with podman under a tag this script prints.
// Why:   step 1's gate review found no repository file assembled that context, so
//        the image could not be rebuilt from the repository alone; this script is
//        that owner, and it never types the base image's tag: the wrapper's
//        resolver prints it.
//
// Usage: node build-gate-image.ts [--tag <tag>] [--base <tag>] [--keep-context]
// Prints the built image's tag last.

import {
  mkdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { GATE_IMAGE_TAG, } from './gate-image-tag.ts';
import {
  oneAfterAnother,
} from './e2e/one-after-another.ts';
import {
  run,
} from './the-gate-builds-child-programs.ts';
import {
  contextCleanup,
  copyCrates,
  fetchBinary,
  packageDir,
} from './the-gate-builds-context-folder.ts';
import {
  isRecord,
  NO_VALUE,
} from './the-gate-builds-values.ts';
import {
  baseImage,
} from './the-gate-images-base-tag.ts';

/**
 What the shared container-limits module of `package/mutation-test/cli-cargo-mutants` gives: the one bound every container gets, and the
 `podman build` options that bound an image build make of it.

 It is loaded at run time because this package's TypeScript project holds only its own files (its `rootDir` is the package
 directory), so the module another package owns cannot be reached by an import specifier here.
 */
type SharedContainerLimit = {
  /**
   The builder that answers the podman options bounding a container build.
   */
  readonly buildLimitArguments: (limits: {
    readonly memory: string;
    readonly cpus: number;
    readonly pidsLimit: number;
  },) => readonly string[];
  /**
   The shared memory, processor and process bound every container gets.
   */
  readonly defaultContainerLimits: {
    readonly memory: string;
    readonly cpus: number;
    readonly pidsLimit: number;
  };
};

/**
 Check the loaded container limit module against its expected shape.

 @param value - what the dynamic import answered

 @returns the checked module

 @throws Error when the module does not carry the shared limits and their builder

 @example
 ```ts
 sharedContainerLimitOf({ value: loaded });
 ```
 */
function sharedContainerLimitOf({ value, }: { readonly value: unknown },): SharedContainerLimit {
  if ((!isRecord(value,)) || ((typeof value.buildLimitArguments) !== 'function')
    || (!isRecord(value.defaultContainerLimits))) {
    throw new Error('the container limit module exports no buildLimitArguments and defaultContainerLimits',);
  }
  /**
   The builder function read out of the loaded module.
   */
  const loaded = value.buildLimitArguments;
  /**
   The shared limits record read out of the loaded module.
   */
  const limits = value.defaultContainerLimits;
  if (((typeof limits.memory) !== 'string') || ((typeof limits.cpus) !== 'number')
    || ((typeof limits.pidsLimit) !== 'number')) {
    throw new Error('the container limit module carries no memory, cpus and pidsLimit limits',);
  }
  return {
    buildLimitArguments: function buildLimitWords(options: {
      readonly memory: string;
      readonly cpus: number;
      readonly pidsLimit: number;
    },): readonly string[] {
      /**
       What the builder answered, checked as a word list before use.
       */
      const words: unknown = Reflect.apply(
        loaded,
        undefined,
        [options,],
      );
      if (!Array.isArray(words,))
        throw new Error('buildLimitArguments answered no word list',);
      return words.filter(function isWord(word: unknown,): word is string {
        return (typeof word) === 'string';
      },);
    },
    defaultContainerLimits: {
      memory: limits.memory,
      cpus: limits.cpus,
      pidsLimit: limits.pidsLimit,
    },
  };
}

/**
 What the dynamic import of the container limit module answered.
 */
const loadedLimits: unknown = await import(
  new URL(
    '../../mutation-test/cli-cargo-mutants/src/container-limits.ts',
    import.meta.url,
  ).href,
);
/**
 The shared bound and its build-argument builder, from the one copy `package/container-limit/core` holds.
 */
const {
  buildLimitArguments,
  defaultContainerLimits,
} = sharedContainerLimitOf({ value: loadedLimits, },);

//region Constants

/**
 The two lock rows whose linux-x64 archives the gate image needs.
 */
const LOCKED_TOOLS = [
  'cargo:monochromatic-file-enforcer-cli',
  'cargo:monochromatic-lint',
] as const;

/**
 The folder name of the context this run builds from, under the package's target folder.
 */
const CONTEXT_FOLDER_NAME = 'gate-image-context';

//endregion Constants

//region Arguments

/**
 The options this run was given.

 @param argv - the arguments after the program name

 @returns the image tag, the base image tag or {@link NO_VALUE}, and whether the context stays

 @example
 ```ts
 optionsOf({ argv: ['--keep-context'], });
 ```
 */
function optionsOf({
  argv,
}: {
  readonly argv: readonly string[];
},): {
  readonly tag: string;
  readonly base: string | typeof NO_VALUE;
  readonly keep: boolean
} {
  /**
   The tag the run named, or the shipped default when it named none.
   */
  const tag = optionValueOf({
    argv,
    flag: '--tag',
  },);
  /**
   The base image tag the run named, or {@link NO_VALUE} when it named none.
   */
  const base = optionValueOf({
    argv,
    flag: '--base',
  },);
  return {
    tag: (tag === NO_VALUE) ? GATE_IMAGE_TAG : tag,
    base,
    keep: argv.includes('--keep-context',),
  };
}

/**
 One option's value from the argument list.

 @param argv - the arguments after the program name

 @param flag - the option word to find

 @returns the word after the flag, or {@link NO_VALUE} when the flag was absent

 @example
 ```ts
 optionValueOf({ argv: ['--tag', 'local'], flag: '--tag' }); // 'local'
 ```
 */
function optionValueOf({
  argv,
  flag,
}: {
  readonly argv: readonly string[];
  readonly flag: string;
},): string | typeof NO_VALUE {
  /**
   Where the flag stands in the argument list, or -1 when it is absent.
   */
  const at = argv.indexOf(flag,);
  if ((at === (-1)) || ((at + 1) >= argv.length))
    return NO_VALUE;
  return argv[at + 1] ?? NO_VALUE;
}

//endregion Arguments

//region Entry point

/**
 The options this run was given.
 */
const chosen = optionsOf({ argv: process.argv
  .slice(2,), },);
/**
 The folder this build writes its context into.
 */
const context = join(
  packageDir(),
  'target',
  CONTEXT_FOLDER_NAME,
);
/**
 The cleanup of the build context, which runs when this script ends.
 */
await using contextStays = contextCleanup({
  context,
  keep: chosen.keep,
},);
await rm(
  context,
  {
    recursive: true,
    force: true,
  },
);
await mkdir(
  context,
  {
    recursive: true,
    mode: 0o700,
  },
);
await oneAfterAnother({
  items: LOCKED_TOOLS,
  run: function fetchOne(row: string,): Promise<void> {
    return fetchBinary({
      context,
      row,
    },);
  },
},);
await copyCrates({ context, },);
await run({
  command: 'cp',
  args: [
    join(
      packageDir(),
      'gate.Containerfile',
    ),
    join(
      context,
      'gate.Containerfile',
    ),
  ],
},);
/**
 The base image tag the resolver printed.
 */
const base = await baseImage({ given: chosen.base, },);
console.log(`base image: ${base}`,);
await run({
  command: 'podman',
  args: [
    'build',
    // `podman build` has no weight, CPU or process option, so memory and a CFS period and quota are what bound it, and
    // they are the shared bound every container gets unless its task asks for another, rather than a figure invented
    // here. This build compiles nothing: it copies the two crates and the Containerfile runs `cargo fetch` for their
    // locked dependencies, which is less than the fuzz sidecar's image build next door does at the same bound.
    ...buildLimitArguments(defaultContainerLimits,),
    '--file',
    join(
      context,
      'gate.Containerfile',
    ),
    '--build-arg',
    `GATE_BASE_IMAGE=${base}`,
    '--tag',
    chosen.tag,
    context,
  ],
},);
console.log(chosen.tag,);

//endregion Entry point

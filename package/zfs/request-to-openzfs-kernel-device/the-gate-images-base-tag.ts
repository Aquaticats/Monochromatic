// Reading the gate base image tag from the wrapper's resolver output.

import {
  capture,
} from './the-gate-builds-child-programs.ts';
import {
  repoRoot,
} from './the-gate-builds-context-folder.ts';
import {
  firstWordOf,
  NO_VALUE,
} from './the-gate-builds-values.ts';

//region Constants

/**
 Sentinel saying the base image resolver printed no tag.
 */
export const NO_BASE_TAG: unique symbol = Symbol('the base image resolver printed no tag',);

/**
 The prefixes a base image resolver line carries before the tag it printed.
 */
const BASE_TAG_PREFIXES = [
  'Built the gate base ',
  'Found the gate base ',
] as const;

//endregion Constants

//region The base tag

/**
 The tag the base image resolver printed in one text.

 @param text - what the resolver printed

 @returns the printed tag, or {@link NO_BASE_TAG} when no line named one

 @example
 ```ts
 gateBaseTagIn({ text: 'Found the gate base ubuntu:24.04' }); // 'ubuntu:24.04'
 ```
 */
export function gateBaseTagIn({ text, }: { readonly text: string },): string | typeof NO_BASE_TAG {
  for (const line of text.split('\n',)) {
    for (const prefix of BASE_TAG_PREFIXES) {
      /**
       Where this prefix starts in the line, or -1 when it is absent.
       */
      const at = line.indexOf(prefix,);
      if (at === (-1))
        continue;
      /**
       The first word after the prefix, which is the tag.
       */
      const tag = firstWordOf({ text: line.slice(at + prefix.length,), },);
      if (tag !== NO_VALUE)
        return tag;
    }
  }
  return NO_BASE_TAG;
}

/**
 The base image the wrapper's resolver prints, built first when absent.
 A `--base` that names another tag is refused instead of used: the resolver owns
 the tag, so building on anything else would build an image the next run of
 this script could not rebuild.

 @param given - the base tag the run named, or {@link NO_VALUE} when it named none

 @returns the base image tag the resolver printed

 @throws Error when the resolver printed no tag or the given tag differs

 @example
 ```ts
 await baseImage({ given: 'ubuntu:24.04' });
 ```
 */
export async function baseImage({
  given,
}: {
  readonly given: string | typeof NO_VALUE;
},): Promise<string> {
  /**
   What the resolver printed.
   */
  const printed = await capture({
    command: 'pants',
    args: [
      '--no-pantsd',
      'run',
      '//package/git-policy/cli:test.git-image',
    ],
    cwd: repoRoot(),
  },);
  /**
   The tag the resolver printed, or {@link NO_BASE_TAG} when no line named one.
   */
  const tag = gateBaseTagIn({ text: printed, },);
  if (tag === NO_BASE_TAG)
    throw new Error(`the base image resolver printed no tag:\n${printed}`,);
  if ((given !== NO_VALUE) && (given !== '')
    && (given !== tag))
    throw new Error(
      `--base names ${given}, and the wrapper's resolver prints ${tag} (pants --no-pantsd run //package/git-policy/cli:test.git-image); drop --base or pass the tag it prints`,
    );
  return tag;
}

//endregion The base tag

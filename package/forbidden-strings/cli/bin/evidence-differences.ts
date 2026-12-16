/**
 Compiled inputs that differ between a retained snapshot and the working tree.
 */
import type { InputDigest } from './evidence-inputs.ts';
import type { ManifestSource } from './guard-control-selection.ts';

/**
 A compiled input that differs between the retained snapshot and the working tree.
 */
export type Difference = {
  readonly path: string;
  readonly tested?: string;
  readonly current?: string;
  readonly addedAfterSnapshot?: boolean;
};

/**
 List the compiled inputs that differ between a retained snapshot and the working tree.

 @param sources - the sources the snapshot recorded

 @param inputs - the digest of every current input

 @returns the changed, removed and newly added inputs

 @example
 ```ts
 const differences = differencesOf({ sources, inputs });
 ```
 */
export function differencesOf({
  sources,
  inputs,
}: {
  readonly sources: readonly ManifestSource[];
  readonly inputs: readonly InputDigest[];
}): readonly Difference[] {
  // Task scripts/docs do not enter Cargo's artifact. Guard-injected source intentionally differs and remains separately labeled.
  /**
   The recorded sources that enter Cargo's artifact.
   */
  const tested = sources.filter(function entersArtifact(source) {
    if (source.path
      .includes('/bin/')) return false;
    return !source.path
      .endsWith('/mise.toml');
  });
  /**
   The current digest of each input path.
   */
  const currentByPath = new Map(inputs.map(function pairOf(input) {
    return [
      input.path,
      input.sha256,
    ] as const;
  }));
  /**
   Paths of the tested sources.
   */
  const testedPaths = new Set(tested.map(function pathOf(source) {
    return source.path;
  }));
  return [
    ...tested.flatMap(function changed(source): readonly Difference[] {
      /**
       The current digest of the same path.
       */
      const current = currentByPath.get(source.path);
      if (source.sha256 === current) return [];
      return [
        {
          path: source.path,
          tested: source.sha256,
          ...(current === undefined ? {} : { current }),
        },
      ];
    }),
    ...inputs
      .filter(function isNew(input) {
        return !testedPaths.has(input.path);
      })
      .map(function added(input): Difference {
        return {
          path: input.path,
          current: input.sha256,
          addedAfterSnapshot: true,
        };
      }),
  ];
}

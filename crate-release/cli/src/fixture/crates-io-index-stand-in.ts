/**
 Lines of a made-up crates.io index file, in the shape of the recorded one beside this file.

 @module
 */

/**
 Write one version as the crates.io index lists it.

 @param version - version text

 @param yanked - whether it is yanked

 @param needs - requirement by crate name

 @returns one line, without its line break

 @example
 ```ts
 indexLine({ version: '0.1.0', needs: { base: '=0.2.0' } });
 ```
 */
export function indexLine({
  version,
  yanked = false,
  needs = {},
}: {
  readonly version: string;
  readonly yanked?: boolean;
  readonly needs?: Readonly<Record<string, string>>;
}): string {
  return JSON.stringify({
    name: 'made-up',
    vers: version,
    deps: Object.entries(needs)
      .map(function dependencyOf([name, requirement]) {
        return {
          name,
          req: requirement,
          kind: 'normal',
        };
      }),
    yanked,
  });
}

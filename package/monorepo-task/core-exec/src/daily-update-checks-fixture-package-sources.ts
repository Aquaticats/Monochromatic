/**
 The declaration and TypeScript files of a pretend package, read from a fixture world the way `readPackageSources` reads
 them from disk.

 It takes the world's file map rather than the world, so it uses nothing of the fixture that the fixture uses of it.

 @module
 */

import type { PackageSources, } from '../dist/final/node/testing-build.mjs';

/**
 A package's declaration and its TypeScript files, read from the world's files.

 @param files - every file of the pretend repository, by absolute path

 @param repository - absolute path of the pretend repository

 @param directory - repository-relative package directory

 @returns the declaration and the sources, each path repository-relative

 @example
 ```ts
 const sources = packageSourcesOf({ files: world.files, repository: '/repo', directory: 'package/a/b', },);
 ```
 */
export function packageSourcesOf({
  files,
  repository,
  directory,
}: {
  readonly files: ReadonlyMap<string, string>;
  readonly repository: string;
  readonly directory: string;
},): PackageSources {
  /**
   Prefix every path of the package starts with.
   */
  const prefix = `${repository}/${directory}/`;
  return {
    declaration: files.get(`${prefix}package.json`,) ?? '',
    sources: [...files.keys()].filter(function isTypeScript(path,) {
      return path.startsWith(prefix,) && path.endsWith('.ts',);
    },)
      .map(function sourceOf(path,) {
        return {
          path: path.slice(repository.length + 1,),
          text: files.get(path,) ?? '',
        };
      },),
  };
}

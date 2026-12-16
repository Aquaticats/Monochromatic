/**
 Holds the repository's marketplace catalog to the plugins it lists.
 
 The catalog named every plugin under `packages/` for months after that folder
 became `package/`, so no plugin could be installed from it and nothing said so.
 
 @module
 */

import {
  existsSync,
  readFileSync,
} from 'node:fs';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 One plugin as the catalog lists it.
 */
type CatalogEntry = {
  readonly name: string;
  readonly source: string;
  readonly description: string;
};

/**
 Repository root, which the catalog's paths start from.
 */
const repositoryRoot = new URL('../../../../', import.meta.url,);

/**
 Plugins the catalog lists.
 */
const { plugins, } = JSON.parse(
  readFileSync(new URL('.claude-plugin/marketplace.json', repositoryRoot,), 'utf8',),
) as { readonly plugins: readonly CatalogEntry[]; };

/**
 Names one plugin's own manifest.

 @param entry - plugin as the catalog lists it

 @returns where the manifest stands when the catalog's path is right

 @example
 ```ts
 manifestOf(plugins[0],);
 ```
 */
function manifestOf(entry: CatalogEntry,): URL {
  return new URL(`${entry.source}/.claude-plugin/plugin.json`, repositoryRoot,);
}

await describe({
  name: 'marketplace catalog',
  children: [
    it({
      name: 'lists plugins only at paths that hold a plugin manifest',
      fn: async () => {
        expect(plugins.length,).toBeGreaterThan(0,);
        expect(
          plugins
            .filter(entry => !existsSync(manifestOf(entry,),),)
            .map(entry => entry.source),
        ).toEqual([],);
      },
    },),
    it({
      name: 'describes each plugin in the words of its own manifest',
      fn: async () => {
        const differing = plugins
          .filter(entry => existsSync(manifestOf(entry,),),)
          .filter((entry,) => {
            const manifest = JSON.parse(readFileSync(manifestOf(entry,), 'utf8',),) as { readonly description: string; };
            return manifest.description !== entry.description;
          },)
          .map(entry => entry.name);
        expect(differing,).toEqual([],);
      },
    },),
  ],
},);

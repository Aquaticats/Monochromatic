/**
 Guards the README and TSDoc examples that declare tool argument schemas.
 
 Every documented schema must be built with `strictArguments`, the builder that
 removes inherited object keys, and the README usage block must compile against
 the built package.
 
 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import * as v from 'valibot';

import {
  createMcpServer,
  defineTool,
  serve,
  strictArguments,
} from '../dist/final/node/index.mjs';

//region Fixtures and helpers

/**
 Package root, one folder above this test's source folder.
 */
const PACKAGE_ROOT = join(import.meta.dirname, '..',);

/**
 Source folder holding the product modules whose TSDoc examples are scanned.
 */
const SOURCE_DIRECTORY = import.meta.dirname;

/**
 Suffix marking a unit test module, excluded from the product scan.
 */
const UNIT_TEST_SUFFIX = '.unit.test.ts';

/**
 The documented README usage call, compiled against the built package.
 
 @example
 ```ts
 await documentedReadmeUsage();
 ```
 */
async function documentedReadmeUsage(): Promise<void> {
  const server = createMcpServer({
    config: {
      name: 'my-server',
      version: '0.1.0',
      instructions: 'Greets people by name.',
    },
    tools: [
      defineTool({
        name: 'greet',
        entry: {
          description: 'Greets by name.',
          schema: strictArguments({
            name: v.pipe(v.string(), v.description('Who to greet',),),
          },),
          handler: async args => ({
            content: [{ type: 'text', text: `Hello, ${String(args.name,)}!`, },],
          }),
        },
      },),
    ],
  },);

  await serve({ server, },);
}

/**
 Extracts the fenced `ts` blocks of TSDoc `@example` tags in one module.
 
 @param source - TypeScript source text to scan
 
 @returns example block texts, each trimmed line by line
 
 @example
 ```ts
 exampleBlocks(source);
 ```
 */
function exampleBlocks(source: string,): string[] {
  const blocks: string[] = [];
  const lines = source.split('\n',);
  let inExample = false;
  let inFence = false;
  let current: string[] = [];
  for (const raw of lines) {
    const line = raw.trim();
    if (!inExample) {
      if (line.includes('@example',)) inExample = true;
      continue;
    }
    if (!inFence) {
      if (line.startsWith('```ts',)) {
        inFence = true;
        current = [];
      }
      continue;
    }
    if (line === '```') {
      blocks.push(current.join('\n',),);
      inFence = false;
      inExample = false;
      current = [];
      continue;
    }
    current.push(line,);
  }
  return blocks;
}

//endregion Fixtures and helpers

await describe({
  name: 'documented tool argument schemas',
  children: [
    it({
      name: 'README usage example imports and calls strictArguments',
      fn: async () => {
        expect(typeof documentedReadmeUsage,).toBe('function',);
        /**
         Package README whose usage block is guarded.
         */
        const readme = await readFile(join(PACKAGE_ROOT, 'README.md',), 'utf8',);
        expect(readme,).toContain('  strictArguments,',);
        expect(readme,).toContain('schema: strictArguments({',);
        expect(readme,).not.toContain('v.strictObject',);
      },
    },),
    it({
      name: 'no TSDoc example teaches v.strictObject for tool argument schemas',
      fn: async () => {
        /**
         Product modules whose TSDoc examples are inspected.
         */
        const entries = await readdir(SOURCE_DIRECTORY, { withFileTypes: true, },);
        /**
         Sources with at least one example block.
         */
        const sources = await Promise.all(
          entries
            .filter(function isProductModule(entry,): boolean {
              return entry.isFile()
                && entry.name.endsWith('.ts',)
                && (!entry.name.endsWith(UNIT_TEST_SUFFIX,));
            },)
            .map(async function readSource(entry,): Promise<{ readonly name: string; readonly text: string; }> {
              return {
                name: entry.name,
                text: await readFile(join(SOURCE_DIRECTORY, entry.name,), 'utf8',),
              };
            },),
        );
        for (const { name, text, } of sources) {
          for (const block of exampleBlocks(text,)) {
            if (block.includes('schema:',))
              expect(block,).not.toContain('v.strictObject',);
          }
        }
      },
    },),
  ],
},);

/**
 Guards the README and TSDoc examples that show the ownership markers.
 
 Each example is self-contained: the README imports only the marker it uses,
 and both TSDoc examples declare the foreign value type they wrap.
 
 @module
 */

import {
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

import type {
  ForeignBorrowed,
  ForeignHostCapability,
} from './index.ts';

//region Compile-time copies of the documented shapes

/**
 Self-contained foreign node type used by the README and TSDoc examples.
 */
type AstNode = {
  readonly type: string;
};

/**
 Host capability type used by the TSDoc example.
 */
type HostApi = {
  readonly registerCommand: (command: {
    readonly handler: () => void;
    readonly name: string;
  },) => void;
};

/**
 Inspects one foreign node as the README example does.
 
 @param node - foreign node value
 
 @returns node type
 
 @example
 ```ts
 inspectNodeExample({ type: 'Identifier' });
 ```
 */
function inspectNodeExample(node: AstNode,): string {
  return node.type;
}

/**
 Accepts a borrowed foreign AST as the README example does.
 
 @param root - borrowed root node
 
 @example
 ```ts
 acceptForeignAstExample({ type: 'Identifier' });
 ```
 */
function acceptForeignAstExample(root: ForeignBorrowed<AstNode>,): void {
  inspectNodeExample(root,);
}

/**
 Registers one command on a foreign host as the TSDoc example does.
 
 @param api - host capability
 
 @example
 ```ts
 registerExample({ registerCommand() {} });
 ```
 */
function registerExample(api: ForeignHostCapability<HostApi>,): void {
  api.registerCommand({ name: 'example', handler() {}, },);
}

//endregion Compile-time copies of the documented shapes

//region Example text helpers

/**
 Extracts the first TypeScript fenced block from a Markdown page.
 
 @param markdown - Markdown source
 
 @returns block text without its fence lines
 
 @example
 ```ts
 fencedBlock('```typescript\nconst x = 1;\n```');
 ```
 */
function fencedBlock(markdown: string,): string {
  const lines = markdown.split('\n',);
  const start = lines.findIndex(function opensFence(line,): boolean {
    return line.startsWith('```typescript',);
  },);
  if (start === (-1))
    throw new Error('README carries no TypeScript usage block',);
  const end = lines.findIndex(function closesFence(line, index,): boolean {
    return (index > start) && (line === '```');
  },);
  if (end === (-1))
    throw new Error('README TypeScript usage block has no closing fence',);
  return lines.slice(start + 1, end,).join('\n',);
}

/**
 Extracts every fenced `ts` block under a TSDoc `@example` tag.
 
 @param source - TypeScript source text
 
 @returns example block texts
 
 @example
 ```ts
 tsdocExamples('@example\n```ts\nconst x = 1;\n```');
 ```
 */
function tsdocExamples(source: string,): string[] {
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
      if (line === '```ts') {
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

//endregion Example text helpers

/**
 Package root, one folder above this test's source folder.
 */
const PACKAGE_ROOT = join(import.meta.dirname, '..',);

/**
 Reads one fenced example from the marker module's TSDoc.

 @param marker - type the example documents

 @returns example block that names the type

 @throws Error when no example names it

 @example
 ```ts
 await tsdocExampleOf({ marker: 'ForeignBorrowed<', });
 ```
 */
async function tsdocExampleOf({ marker, }: { readonly marker: string; },): Promise<string> {
  const examples = tsdocExamples(await readFile(join(import.meta.dirname, 'index.ts',), 'utf8',),);
  const example = examples.find(function namesTheMarker(block,): boolean {
    return block.includes(marker,);
  },);
  if (example === undefined)
    throw new Error(`marker TSDoc example of ${marker} is missing`,);
  return example;
}

await describe({
  name: '',
  children: [
    it({
      name: 'the README usage block imports only the marker it uses and declares its own node type',
      fn: async function readmeExampleIsSelfContained(): Promise<void> {
        /**
         README usage block guarded by this test.
         */
        const readmeBlock = fencedBlock(await readFile(join(PACKAGE_ROOT, 'README.md',), 'utf8',),);
        expect(readmeBlock,).toContain("import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';",);
        expect(readmeBlock,).not.toContain('ForeignHostCapability',);
        expect(readmeBlock,).not.toContain('ESTree',);
        expect(readmeBlock,).toContain('ForeignBorrowed<AstNode>',);
      },
    },),
    it({
      name: 'the TSDoc example of ForeignBorrowed imports it and declares what it wraps',
      fn: async function borrowedExampleIsSelfContained(): Promise<void> {
        /**
         Example documenting ForeignBorrowed.
         */
        const borrowedExample = await tsdocExampleOf({ marker: 'ForeignBorrowed<', },);
        expect(borrowedExample,).toContain('import type { ForeignBorrowed, }',);
        expect(borrowedExample,).toContain('ForeignBorrowed<AstNode>',);
        expect(borrowedExample,).not.toContain('ESTree',);
      },
    },),
    it({
      name: 'the TSDoc example of ForeignHostCapability imports it and declares what it wraps',
      fn: async function hostExampleIsSelfContained(): Promise<void> {
        /**
         Example documenting ForeignHostCapability.
         */
        const hostExample = await tsdocExampleOf({ marker: 'ForeignHostCapability<', },);
        expect(hostExample,).toContain('import type { ForeignHostCapability, }',);
        expect(hostExample,).toContain('ForeignHostCapability<HostApi>',);
        expect(hostExample,).not.toContain('ExtensionAPI',);
      },
    },),
    it({
      name: 'the compiled copies of the examples run',
      fn: async function compiledExamplesRun(): Promise<void> {
        /**
         Names recorded by the compiled host-capability call.
         */
        const registeredNames: string[] = [];
        registerExample({
          registerCommand(command,) {
            registeredNames.push(command.name,);
            command.handler();
          },
        },);
        acceptForeignAstExample({ type: 'Identifier', },);
        expect(registeredNames,).toEqual(['example',],);
      },
    },),
  ],
},);

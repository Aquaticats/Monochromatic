/**
 Guards the README usage example against the parser's exported types.
 
 The example must narrow `document` away from `FIGMA_DOCUMENT_ABSENT` and
 `nodeChanges` away from `unknown` before reading its length.
 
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

import {
  FIGMA_DOCUMENT_ABSENT,
  parseFigmaFile,
} from '../dist/final/node/index.mjs';

//region Compiled example

/**
 The documented usage call, compiled against the built package.
 
 @example
 ```ts
 await documentedReadmeUsage();
 ```
 */
async function documentedReadmeUsage(): Promise<void> {
  const file = await parseFigmaFile('/path/to/design.fig',);

  console.log(file.fileType,);
  console.log(file.meta.fileName,);
  if (file.document !== FIGMA_DOCUMENT_ABSENT) {
    const { nodeChanges, } = file.document;
    if (Array.isArray(nodeChanges,))
      console.log(nodeChanges.length,);
  }
  console.log(file.images.size,);
  console.log(file.canvasVersion,);
}

//endregion Compiled example

await describe({
  name: 'README usage example',
  children: [
    it({
      name: 'guards document and nodeChanges before reading the node count',
      fn: async () => {
        expect(typeof documentedReadmeUsage,).toBe('function',);
        /**
         Package README whose usage example is guarded.
         */
        const readme = await readFile(join(import.meta.dirname, '..', 'README.md',), 'utf8',);
        expect(readme,).toContain('FIGMA_DOCUMENT_ABSENT,',);
        expect(readme,).toContain('if (file.document !== FIGMA_DOCUMENT_ABSENT) {',);
        expect(readme,).toContain('if (Array.isArray(nodeChanges,))',);
        expect(readme,).not.toContain('file.document?.nodeChanges?.length',);
      },
    },),
  ],
},);

/**
 Tests for the notice text helpers.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  heading,
  htmlToText,
  newline,
  readText,
  readTextFile,
  rule,
  subheading,
} from '../dist/final/neutral/index.mjs';

await describe({
  name: rule.name,
  children: [
    it({
      name: 'repeats one character forty times',
      fn: async () => {
        expect(rule('=',),).toHaveLength(40,);
        expect(rule('=',),).toBe('='.repeat(40,),);
      },
    },),
  ],
},);

await describe({
  name: heading.name,
  children: [
    it({
      name: 'wraps a title between equals rules',
      fn: async () => {
        expect(heading('Title',),).toBe(`${'='.repeat(40,)}${newline}Title${newline}${'='.repeat(40,)}${newline}`,);
      },
    },),
  ],
},);

await describe({
  name: subheading.name,
  children: [
    it({
      name: 'puts a dashed rule under a title',
      fn: async () => {
        expect(subheading('Part',),).toBe(`Part${newline}${'-'.repeat(40,)}${newline}`,);
      },
    },),
  ],
},);

await describe({
  name: readText.name,
  children: [
    it({
      name: 'normalizes CRLF and trims trailing blank lines',
      fn: async () => {
        expect(readText('one\r\ntwo\r\n\r\n',),).toBe(`one${newline}two`,);
      },
    },),
  ],
},);

await describe({
  name: readTextFile.name,
  children: [
    it({
      name: 'reads and normalizes a file',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'notices-read-',),);
        /**
         Fixture file with CRLF endings.
         */
        const path = join(directory.path, 'license.txt',);
        await writeFile(path, 'first\r\nsecond\r\n',);
        expect(await readTextFile({ path, },),).toBe(`first${newline}second`,);
      },
    },),
  ],
},);

await describe({
  name: htmlToText.name,
  children: [
    it({
      name: 'keeps paragraph text and decodes the Rust notice entities',
      fn: async () => {
        /**
         Fixture HTML shaped like the toolchain's standard-library notice.
         */
        const html = '<head><title>Ignored</title></head><p>One</p><script>x()</script>'
          + '<h1>Two &amp; &lt;three&gt; &quot;q&quot; &#39;s&#39; &#65;</h1><br/>Last    ';
        expect(htmlToText(html,),).toBe(`One${newline}Two & <three> "q" 's' A${newline}${newline}Last`,);
      },
    },),
  ],
},);

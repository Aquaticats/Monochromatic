/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// What: each IDE image is given every build argument its Containerfile declares, and no other.
// Why: an argument that is missing stops the image build, and only a machine without the image would notice.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

import { ideImageBuildArguments } from './image-build-arguments.ts';

for (const { release, containerfile } of [
  { release: false, containerfile: 'Containerfile' },
  { release: true, containerfile: 'Containerfile.release' },
]) {
  void test(`gives ${containerfile} the arguments it declares`, async () => {
    const text = await readFile(new URL(`../${containerfile}`, import.meta.url), 'utf8');
    const declared = text.split('\n')
      .filter(line => line.startsWith('ARG '))
      .map(line => line.slice('ARG '.length).split('=')[0]);
    const options = await ideImageBuildArguments({ release });
    const values = options.filter(option => option !== '--build-arg');
    assert.equal(options.length, values.length * 2);
    assert.equal(values.length, declared.length);
    assert.deepEqual(new Set(values.map(value => value.split('=')[0])), new Set(declared));
    assert.equal(values.every(value => value.split('=')[1] !== ''), true);
  });
}

void test('splits a command that prints several arguments', async () => {
  const options = await ideImageBuildArguments({
    release: true,
    print: ({ command }) => Promise.resolve(`${command}=1\nSECOND=2\n`),
  });
  assert.deepEqual(options, [
    '--build-arg', 'locked-rust-toolchain.ts=1', '--build-arg', 'SECOND=2',
    '--build-arg', 'locked-tool-build-arguments.ts=1', '--build-arg', 'SECOND=2',
  ]);
});

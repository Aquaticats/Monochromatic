/**
 The machines a `runs-on` expression chooses from are read in the forms the workflows write, and any other form gives none,
 so a test that asks for a job's system never takes a guess for an answer.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  machinesChosenBy,
  matrixKeysChosenBetween,
} from './machines-a-runs-on-expression-chooses-from-fixture.ts';

await describe({
  name: matrixKeysChosenBetween.name,
  children: [
    it({
      name: 'reads both keys, inside fromJSON or not',
      fn: async () => {
        expect(matrixKeysChosenBetween(`\${{ (vars.ON == 'true') && matrix.runner || fromJSON(matrix.preferred) }}`,),)
          .toStrictEqual([
            'runner',
            'preferred',
          ],);
        expect(matrixKeysChosenBetween(`\${{ (a) && matrix.one || matrix.other }}`,),).toStrictEqual([
          'one',
          'other',
        ],);
      },
    },),
    it({
      name: 'gives none when a machine comes from elsewhere, for more than two machines and without a condition',
      fn: async () => {
        for (const other of [
          'ubuntu-latest',
          `\${{ matrix.runner }}`,
          `\${{ (a) && matrix.runner || 'ubuntu-latest' }}`,
          `\${{ (a) && matrix.one || matrix.two || matrix.three }}`,
          `\${{ a && matrix.one || matrix.two }}`,
        ]) expect(matrixKeysChosenBetween(other,),).toStrictEqual([],);
      },
    },),
  ],
},);

await describe({
  name: machinesChosenBy.name,
  children: [
    it({
      name: 'reads both machines, the first label of a list among them',
      fn: async () => {
        expect(machinesChosenBy(`\${{ (github.event_name == 'schedule') && 'ubuntu-latest' || 'macos-latest' }}`,),)
          .toStrictEqual([
            'ubuntu-latest',
            'macos-latest',
          ],);
        expect(machinesChosenBy(`\${{ (a || b == ')') && 'ubuntu-latest' || fromJSON('["a-machine", "its-cache"]') }}`,),)
          .toStrictEqual([
            'ubuntu-latest',
            'a-machine',
          ],);
        expect(machinesChosenBy(`\${{ (a) && fromJSON('["a-machine"]') || fromJSON('["another", "cache"]') }}`,),)
          .toStrictEqual([
            'a-machine',
            'another',
          ],);
      },
    },),
    it({
      name: 'gives none for a plain label, a matrix, a machine from elsewhere and a condition that never closes',
      fn: async () => {
        for (const other of [
          'ubuntu-latest',
          `\${{ matrix.runner }}`,
          `\${{ (a) && matrix.runner || 'ubuntu-latest' }}`,
          `\${{ (a) && 'ubuntu-latest' || 'windows-latest' || 'macos-latest' }}`,
          `\${{ (a && 'ubuntu-latest' || 'windows-latest' }}`,
          `\${{ a && 'ubuntu-latest' || 'windows-latest' }}`,
        ]) expect(machinesChosenBy(other,),).toStrictEqual([],);
      },
    },),
    it({
      name: 'names no machine for an empty list, so the reader sees an empty label and not a missing one',
      fn: async () => {
        expect(machinesChosenBy(`\${{ (a) && fromJSON('[]') || 'ubuntu-latest' }}`,),).toStrictEqual([
          '',
          'ubuntu-latest',
        ],);
      },
    },),
  ],
},);

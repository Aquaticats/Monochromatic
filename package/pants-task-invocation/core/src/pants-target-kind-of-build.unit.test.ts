/**
 Controls for reading which kind of Pants target a committed BUILD file declares under one name.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { fileURLToPath, } from 'node:url';

import {
  NO_TARGET_KIND,
  pantsTargetKindOfAddress,
  targetKindInBuildText,
} from './index.ts';

//region Constants

/**
 Repository root holding the committed BUILD files the reader reads.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

//endregion Constants

await describe({
  name: targetKindInBuildText.name,
  children: [
    it({
      name: 'reads the kind of a declaration written on one line or over several, and only its own name argument',
      fn: async () => {
        /**
         One declaration of each layout, with a nested call that names something else.
         */
        const text = [
          'files(name="one-line", sources=[])',
          'adhoc_tool(',
          '    name="over-lines",',
          '    args=[parametrize(name="nested")],',
          ')',
          '',
        ].join('\n',);
        expect([
          'one-line',
          'over-lines',
          'nested',
          'absent',
        ].map(function kindOf(targetName,) {
          return targetKindInBuildText({
            text,
            targetName,
          },);
        },),)
          .toStrictEqual([
            'files',
            'adhoc_tool',
            NO_TARGET_KIND,
            NO_TARGET_KIND,
          ],);
      },
    },),
    it({
      name: 'finds no kind for a name that is put together rather than written',
      fn: async () => {
        expect([
          'run_shell_command(name=f"{x}task")',
          'run_shell_command(name="ta" "sk")',
          'run_shell_command(name="task" + x)',
          'run_shell_command(x.name="task")',
          'run_shell_command(name="task"',
          '"unclosed',
        ].map(function kindOf(text,) {
          return targetKindInBuildText({
            text,
            targetName: 'task',
          },);
        },),)
          .toStrictEqual(Array.from(
            { length: 6, },
            function none() {
              return NO_TARGET_KIND;
            },
          ),);
      },
    },),
    it({
      name: 'answers for this repository as its BUILD files are written',
      fn: async () => {
        expect([
          '//package/monorepo-task/core-exec:lint.oxlint',
          '//package/monorepo-task/core-exec:build',
          '//:pants',
          'package/monorepo-task/core-exec:build',
        ].map(function kindOf(address,) {
          return pantsTargetKindOfAddress({
            address,
            repositoryRoot: REPOSITORY_ROOT,
          },);
        },),)
          .toStrictEqual([
            'run_shell_command',
            'adhoc_tool',
            'system_binary',
            NO_TARGET_KIND,
          ],);
      },
    },),
  ],
},);

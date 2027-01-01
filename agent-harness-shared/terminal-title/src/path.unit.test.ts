/**
 Tests for smart terminal title paths.
 */

import windowsPath from 'node:path/win32';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { terminalTitlePath, } from '@monochromatic-dev/agent-harness-shared-terminal-title';

await describe({
  name: terminalTitlePath.name,
  children: [
    it({
      name: 'keeps relative path context',
      fn: async () => {
        expect(terminalTitlePath({ filePath: 'src/index.ts', },),).toBe('src/index.ts',);
      },
    },),
    it({
      name: 'trims trivial current-directory prefix',
      fn: async () => {
        expect(terminalTitlePath({ filePath: './src/index.ts', },),).toBe('src/index.ts',);
      },
    },),
    it({
      name: 'uses cwd-relative path for absolute path inside cwd',
      fn: async () => {
        expect(
          terminalTitlePath({
            filePath: '/repo/src/index.ts',
            cwd: '/repo',
          },),
        ).toBe('src/index.ts',);
      },
    },),
    it({
      name: 'uses tail context for absolute path without cwd match',
      fn: async () => {
        expect(terminalTitlePath({ filePath: '/fixture/homedir/project/src/index.ts', },),).toBe(
          'src/index.ts',
        );
      },
    },),
    it({
      name: 'trims a Windows current-directory prefix',
      fn: async () => {
        const relativePath = windowsPath.join('src', 'index.ts',);
        expect(
          terminalTitlePath({ filePath: `.${windowsPath.sep}${relativePath}`, },),
        ).toBe(relativePath,);
      },
    },),
    it({
      name: 'uses tail context for a Windows relative climb from cwd',
      fn: async () => {
        const windowsCwd = windowsPath.join('C:\\', 'repo',);
        const windowsFile = windowsPath.join('C:\\', 'other', 'secret.txt',);
        const windowsRelative = windowsPath.relative(windowsCwd, windowsFile,);
        const posixCwd = '/repo';
        const filePath = `${posixCwd}/${windowsRelative}`;
        const expectedTail = windowsRelative
          .split(windowsPath.sep,)
          .slice(-2,)
          .join('/');

        expect(
          terminalTitlePath({
            filePath,
            cwd: posixCwd,
          },),
        ).toBe(expectedTail,);
      },
    },),
  ],
},);

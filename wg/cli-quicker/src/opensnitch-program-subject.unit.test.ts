import {
  chmod,
  realpath,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  commandLineWords,
  resolveProgramSubject,
} from '../dist/final/node/opensnitch-program-subject.mjs';
import { createScratch, } from './fixture.toolchain-rules.ts';

await describe({
  name: resolveProgramSubject.name,
  concurrency: 1,
  children: [
    it({
      name: 'resolves an explicit program path to its real path and command line',
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-subject-plain-', },);
        /**
         Executable file standing in for a compiled program.
         */
        const program = join(root.path, 'program',);
        await writeFile(program, 'not a script\n', { mode: 0o700, },);
        /**
         Resolution of the program path without arguments.
         */
        const plain = await resolveProgramSubject({ word: program, },);
        expect(plain,).toEqual({
          kind: 'resolved',
          processPath: await realpath(program,),
          commandLine: program,
        },);
        /**
         Resolution of the program path with two arguments.
         */
        const withArguments = await resolveProgramSubject({
          word: program,
          argumentsAfter: ['one', 'two',],
        },);
        expect(withArguments,).toEqual({
          kind: 'resolved',
          processPath: await realpath(program,),
          commandLine: `${program} one two`,
        },);
      },
    },),
    it({
      name: 'resolves a symbolic link to the target real path',
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-subject-link-', },);
        /**
         Target file and the link the shell would run.
         */
        const target = join(root.path, 'target',);
        const link = join(root.path, 'link',);
        await writeFile(target, 'binary\n', { mode: 0o700, },);
        await symlink(target, link,);
        /**
         Resolution of the link path.
         */
        const resolution = await resolveProgramSubject({ word: link, },);
        expect(resolution,).toEqual({
          kind: 'resolved',
          processPath: await realpath(target,),
          commandLine: link,
        },);
      },
    },),
    it({
      name: 'searches PATH for a bare program name',
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-subject-path-', },);
        /**
         Executable file found through PATH.
         */
        const program = join(root.path, 'mytool',);
        await writeFile(program, 'binary\n', { mode: 0o700, },);
        /**
         Resolution of the bare word with arguments.
         */
        const resolution = await resolveProgramSubject({
          word: 'mytool',
          argumentsAfter: ['check',],
          searchPath: root.path,
        },);
        expect(resolution,).toEqual({
          kind: 'resolved',
          processPath: await realpath(program,),
          commandLine: 'mytool check',
        },);
      },
    },),
    it({
      name: 'reports a bare word absent from PATH and an explicit path that is missing, a directory, or not executable',
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-subject-missing-', },);
        /**
         Resolution of a bare name with an empty search path.
         */
        const notInPath = await resolveProgramSubject({
          word: 'missing-tool',
          searchPath: '',
        },);
        expect(notInPath.kind,).toBe('unresolved',);
        expect(notInPath.kind === 'unresolved' ? notInPath.reason : '',).toContain('not found in PATH',);
        /**
         Resolution of an explicit path that does not exist.
         */
        const missing = await resolveProgramSubject({ word: join(root.path, 'absent',), },);
        expect(missing.kind,).toBe('unresolved',);
        expect(missing.kind === 'unresolved' ? missing.reason : '',).toContain('no such file',);
        /**
         Resolution of a directory path.
         */
        const directory = await resolveProgramSubject({ word: root.path, },);
        expect(directory.kind,).toBe('unresolved',);
        expect(directory.kind === 'unresolved' ? directory.reason : '',).toContain('not a regular file',);
        /**
         Non-executable file path.
         */
        const plainFile = join(root.path, 'plain',);
        await writeFile(plainFile, 'binary\n', { mode: 0o600, },);
        /**
         Resolution of the non-executable file.
         */
        const notExecutable = await resolveProgramSubject({ word: plainFile, },);
        expect(notExecutable.kind,).toBe('unresolved',);
        expect(notExecutable.kind === 'unresolved' ? notExecutable.reason : '',).toContain('is not executable',);
      },
    },),
    it({
      name: 'resolves a script to its interpreter real path and the command line the kernel builds',
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-subject-script-', },);
        /**
         Stand-in interpreter executable, so the test needs no shell of the computer.
         */
        const interpreterPath = join(root.path, 'interpreter',);
        await writeFile(interpreterPath, 'stand-in interpreter the test never runs\n', { mode: 0o700, },);
        /**
         Script file with a direct interpreter shebang.
         */
        const script = join(root.path, 'script',);
        await writeFile(script, `#!${interpreterPath}\necho hello\n`, { mode: 0o700, },);
        /**
         Resolution of the script with two arguments.
         */
        const resolution = await resolveProgramSubject({
          word: script,
          argumentsAfter: ['one', 'two',],
        },);
        expect(resolution,).toEqual({
          kind: 'resolved',
          processPath: await realpath(interpreterPath,),
          commandLine: `${interpreterPath} ${script} one two`,
        },);
      },
    },),
    it({
      name: 'answers not known for a script that runs through env or an interpreter that is itself a script',
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-subject-nested-', },);
        /**
         Stand-in interpreter named env, so the test needs no env program of the computer.
         */
        const envPath = join(root.path, 'env',);
        await writeFile(envPath, 'stand-in interpreter the test never runs\n', { mode: 0o700, },);
        /**
         Script whose interpreter is env.
         */
        const envScript = join(root.path, 'env-script',);
        await writeFile(envScript, `#!${envPath} node\n`, { mode: 0o700, },);
        /**
         Resolution of the env script.
         */
        const envResolution = await resolveProgramSubject({ word: envScript, },);
        expect(envResolution.kind,).toBe('not known',);
        expect(envResolution.kind === 'not known' ? envResolution.reason : '',).toContain(envPath,);
        /**
         Interpreter file that is itself a script.
         */
        const inner = join(root.path, 'inner-script',);
        await writeFile(inner, `#!${envPath}\n`, { mode: 0o700, },);
        /**
         Script naming the script interpreter.
         */
        const outer = join(root.path, 'outer-script',);
        await writeFile(outer, `#!${inner}\n`, { mode: 0o700, },);
        /**
         Resolution of the script with a script interpreter.
         */
        const nestedResolution = await resolveProgramSubject({ word: outer, },);
        expect(nestedResolution.kind,).toBe('not known',);
        expect(nestedResolution.kind === 'not known' ? nestedResolution.reason : '',).toContain(
          'is itself a script',
        );
      },
    },),
    it({
      name: 'reports an empty interpreter line and a file whose first bytes cannot be read',
      skip: process.getuid?.() === 0 ? 'root reads a mode 111 file' : false,
      fn: async () => {
        await using root = await createScratch({ prefix: 'wg-quicker-subject-broken-', },);
        /**
         Script with no interpreter named.
         */
        const emptyShebang = join(root.path, 'empty-shebang',);
        await writeFile(emptyShebang, '#!\n', { mode: 0o700, },);
        /**
         Resolution of the empty shebang script.
         */
        const emptyResolution = await resolveProgramSubject({ word: emptyShebang, },);
        expect(emptyResolution.kind,).toBe('unresolved',);
        expect(emptyResolution.kind === 'unresolved' ? emptyResolution.reason : '',).toContain(
          'empty interpreter line',
        );
        /**
         Executable file with no read permission.
         */
        const unreadable = join(root.path, 'unreadable',);
        await writeFile(unreadable, 'binary\n',);
        await chmod(unreadable, 0o111,);
        /**
         Resolution of the unreadable executable.
         */
        const unreadableResolution = await resolveProgramSubject({ word: unreadable, },);
        expect(unreadableResolution.kind,).toBe('not known',);
        expect(unreadableResolution.kind === 'not known' ? unreadableResolution.reason : '',).toContain(
          'could not read',
        );
      },
    },),
  ],
},);

await describe({
  name: commandLineWords.name,
  children: [
    it({
      name: 'splits a command line on runs of whitespace and drops empty words',
      fn: async () => {
        expect(commandLineWords({ text: '  git   status\t--short\n', },),).toEqual([
          'git',
          'status',
          '--short',
        ],);
        expect(commandLineWords({ text: '   ', },),).toEqual([],);
      },
    },),
  ],
},);

/**
 Tests the disposable runner's own guarantees: the scratch folders it makes, the runner files it empties, the stand-in
 `curl` answers and records, the recording stand-ins, the script helpers and an archive it writes.

 @module
 */

import {
  createHash,
} from 'node:crypto';
import {
  readFile,
  stat,
  writeFile,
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
  createStepFixture,
} from './github-actions-step-fixture.ts';
import {
  readIfPresent,
  writeScript,
} from './github-actions-step-fixture-process.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

await describe({
  name: '',
  children: [
    it({
      name: 'makes a scratch checkout, runner folder and stand-in programs, and empties its runner files for each run',
      fn: async () => {
        await using fixture = await createStepFixture();
        const run = await fixture.run({
          command: [
            process.execPath,
            '-e',
            String.raw`const fs = require('node:fs'); fs.appendFileSync(process.env.GITHUB_OUTPUT, 'out=1\n'); console.log('said'); console.error('warned'); process.exit(3);`,
          ],
          env: {},
        },);
        expect(run.status,).toBe(3,);
        expect(run.stdout,).toBe('said\n',);
        expect(run.stderr,).toBe('warned\n',);
        expect(run.githubOutput,).toBe('out=1\n',);
        const second = await fixture.run({
          command: [
            process.execPath,
            '-e',
            'process.exit(0);',
          ],
          env: {},
        },);
        expect(second.githubOutput,).toBe('',);
      },
    },),
    it({
      name: 'answers the stand-in curl from the scenario and records its arguments',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.answerCurl([
          {
            urlIncludes: 'example.test/file',
            status: 200,
            body: 'payload',
          },
        ],);
        const output = join(fixture.root, 'curl-body',);
        const run = await fixture.run({
          command: [
            'curl',
            '--silent',
            '--output',
            output,
            'https://example.test/file',
          ],
          env: {},
        },);
        expect(run.status,).toBe(0,);
        expect(await readFile(output, 'utf8',),).toBe('payload',);
        const calls = (await readIfPresent(join(fixture.records, 'curl-calls.jsonl',),))
          .trim()
          .split('\n',)
          .map(function parse(line: string,): readonly string[] {
            return JSON.parse(line,) as readonly string[];
          },);
        expect(calls,).toEqual([[
          '--silent',
          '--output',
          output,
          'https://example.test/file',
        ],],);
      },
    },),
    it({
      name: 'reads an absent runner file as empty and a written one as its text',
      fn: async () => {
        await using fixture = await createStepFixture();
        const present = join(fixture.root, 'present',);
        const absent = join(fixture.root, 'absent',);
        await writeFile(present, 'kept\n',);
        expect(await readIfPresent(present,),).toBe('kept\n',);
        expect(await readIfPresent(absent,),).toBe('',);
      },
    },),
    it({
      name: 'writes an executable script with the interpreter line',
      fn: async () => {
        await using fixture = await createStepFixture();
        const path = join(fixture.root, 'program.cjs',);
        await writeScript({
          path,
          source: 'process.stdout.write("ran");',
        },);
        const text = await readFile(path, 'utf8',);
        expect(text,).toBe(`#!${process.execPath}\nprocess.stdout.write("ran");`,);
        const { mode, } = await stat(path,);
        expect((mode & 0o111) !== 0,).toBe(true,);
      },
    },),
    it({
      name: 'records the arguments of a stand-in program and lets callsOf read them back',
      fn: async () => {
        await using fixture = await createStepFixture();
        await writeRecorder({
          fixture,
          name: 'recorder',
          body: '',
        },);
        const run = await fixture.run({
          command: ['recorder', 'first', 'second',],
          env: {},
        },);
        expect(run.status,).toBe(0,);
        expect(await callsOf({
          fixture,
          name: 'recorder',
        },),).toEqual([['first', 'second',],],);
      },
    },),
    it({
      name: 'runs a step program from an explicit folder with the runner environment',
      fn: async () => {
        await using fixture = await createStepFixture();
        const directory = fixture.checkout;
        const program = join(directory, 'sample-step.cjs',);
        await writeScript({
          path: program,
          source: String.raw`const fs = require('node:fs'); fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY, 'summary\n'); process.stdout.write(process.argv[2] ?? '');`,
        },);
        const run = await runStepProgram({
          fixture,
          program: 'sample-step.cjs',
          args: ['given',],
          env: {},
          directory,
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toBe('given',);
        expect(run.githubSummary,).toBe('summary\n',);
      },
    },),
    it({
      name: 'writes the lock file in the scratch checkout and an archive with its SHA-256',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock({ tools: {}, },);
        const lockText = await readFile(join(fixture.checkout, 'chromapm.lock.json',), 'utf8',);
        expect(JSON.parse(lockText,),).toEqual({ tools: {}, },);
        const archive = await fixture.makeArchive({
          name: 'tool.tar.gz',
          top: 'tool',
          members: { 'run': 'process.exit(0);', },
        },);
        expect(archive.sha256,).toBe(createHash('sha256',)
          .update(await readFile(archive.path,),)
          .digest('hex',),);
      },
    },),
  ],
},);

/**
 Exercise the shipped command in a private home. Only the test's notify-send and Node
 are on PATH. Neither the desktop nor a project key can participate.

 @module
 */

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { execFileSync, } from 'node:child_process';
import { readFileSync, symlinkSync, writeFileSync, } from 'node:fs';
import { mkdtempDisposable, } from 'node:fs/promises';
import { join, resolve, } from 'node:path';

//region Isolated hook process

/** The checked-in entry is what both hosts run. */
const BUNDLE = resolve(import.meta.dirname, '../bundle/node/index.mjs',);

/** A failed delivery records its arguments too, so the next attempt can be distinguished from a suppressed one. */
const RECORDER = [
  '#!/usr/bin/env node',
  String.raw`require('node:fs').appendFileSync('calls', JSON.stringify(process.argv.slice(2)) + '\n')`,
  "if (process.env.FAIL_DELIVERY) throw new Error('no desktop')",
].join('\n',);

/** Example answer that must never reach the desktop. */
const ANSWER = 'The private sample passed.';

/** Session names are data even when a host supplies a path-like value. */
const SESSION = '../sample session';

/** Place the recorder on the private path. */
function installRecorder(home: string,): void {
  symlinkSync(process.execPath, join(home, 'node',),);
  writeFileSync(join(home, 'notify-send',), RECORDER, { mode: 0o700, },);
  writeFileSync(join(home, 'history',), '{"type":"user","origin":{"kind":"human"}}\n',);
}

/** Each call starts a new hook process, including repeated stops in the same session. */
function stop({
  home,
  session = SESSION,
  fail = false,
  message = ANSWER,
}: {
  readonly home: string;
  readonly session?: string;
  readonly fail?: boolean;
  readonly message?: string;
},): string {
  return execFileSync(process.execPath, [BUNDLE,], {
    cwd: home,
    stdio: ['pipe', 'pipe', 'pipe',],
    env: {
      HOME: home,
      PATH: home,
      MONOCHROMATIC_STOP_AUTO_CONTINUE: 'on',
      ...(fail ? { FAIL_DELIVERY: 'yes', } : {}),
    },
    input: JSON.stringify({
      session_id: session,
      transcript_path: join(home, 'history',),
      hook_event_name: 'Stop',
      cwd: home,
      permission_mode: 'default',
      stop_hook_active: false,
      last_assistant_message: message,
    },),
    encoding: 'utf8',
  },);
}

/** Arguments actually received by notify-send, one invocation per line. */
function attempts(home: string,): readonly string[] {
  return readFileSync(join(home, 'calls',), 'utf8',).trimEnd().split('\n',);
}

//endregion Isolated hook process

await describe({
  name: 'missing Gateway key, against the built hook',
  children: [
    it({
      name: 'notifies once per session without exposing the reply, path or session name',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'stop-key-',),);
        const { path: home, } = fixture;
        installRecorder(home,);
        expect(stop({ home, },),).toBe('{}',);
        const first = attempts(home,);
        expect(first,).toHaveLength(1,);
        const payload = first.join('',);
        expect(payload,).toContain('STOP_REMINDER_LLMGATEWAY_API_KEY',);
        expect(payload,).not.toContain(ANSWER,);
        expect(payload,).not.toContain(SESSION,);
        expect(payload,).not.toContain(home,);
        expect(stop({ home, },),).toBe('{}',);
        expect(attempts(home,),).toEqual(first,);
        expect(stop({ home, session: 'another', },),).toBe('{}',);
        expect(attempts(home,),).toHaveLength(first.length + 1,);
      },
    },),
    it({
      name: 'retries a failed delivery, records only success and keeps independent wording checks',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'stop-key-retry-',),);
        const { path: home, } = fixture;
        installRecorder(home,);
        expect(stop({ home, fail: true, },),).toBe('{}',);
        const failed = attempts(home,);
        expect(failed,).toHaveLength(1,);
        expect(stop({ home, message: 'It probably passed.', },),).toContain('uncertain language',);
        const sent = attempts(home,);
        expect(sent,).toHaveLength(failed.length + 1,);
        expect(stop({ home, },),).toBe('{}',);
        expect(attempts(home,),).toEqual(sent,);
      },
    },),
  ],
},);

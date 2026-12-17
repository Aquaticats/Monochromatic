import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Path of the unit file the repository keeps; the installed copy in `~/.config/systemd/user` is a copy of it.
 */
const UNIT = join(import.meta.dirname, '..', 'systemd', 'claude-cpu-watch.service',);

/**
 The `key=value` lines of one section of a unit file, in order.

 @param text - the unit file
 
 @param section - the section name without brackets
 
 @returns the lines of that section that hold an assignment
 */
function sectionLines(
  {
    text,
    section,
  }: {
    readonly text: string;
    readonly section: string;
  },
): readonly string[] {
  /**
   The text after the section header, up to the next header.
   */
  const afterHeader = text.split(`[${section}]\n`,)[1] ?? '';
  return (afterHeader.split('\n[',)[0] ?? '').split('\n',)
    .filter(function isAssignment(line,) {
      return line.includes('=',) && (!line.startsWith('#',));
    },);
}

await describe({
  name: 'claude-cpu-watch.service',
  children: [
    it({
      name: 'starts the installed current bundle with the toolchain node exposure link, never the checkout source, and restarts it thirty seconds after a failure',
      fn: async function startsInstalledBundle() {
        const service = sectionLines({ text: await readFile(UNIT, 'utf8',), section: 'Service', },);
        expect(service,).toContain(
          'ExecStart=%h/.local/share/monochromatic-dev/toolchain-global/exposure/node %h/.local/share/claude-cpu-cap/daemon/current/cpu-watch.mjs',
        );
        expect(service.some((line,) => line.includes('src/cpu-watch.ts',),),).toBe(false,);
        expect(service,).toContain('Restart=on-failure',);
        expect(service,).toContain('RestartSec=30',);
      },
    },),
    it({
      name: 'starts the watcher in the end mode, which ends a hook run that makes no progress with its descendants',
      fn: async function startsInEndMode() {
        const service = sectionLines({ text: await readFile(UNIT, 'utf8',), section: 'Service', },);
        // The owner switched the ending on at 2026-12-06T07:48:51-05:00, after the session named the two hooks that
        // wait by design; this control holds the repository's unit to that answer.
        expect(service,).toContain('Environment=CPU_WATCH_HOOK_RUN_MODE=end',);
        expect(service,).not.toContain('Environment=CPU_WATCH_HOOK_RUN_MODE=report',);
      },
    },),
    it({
      name: 'never reaches a permanent failed state: no start limit in the unit section, no check before the daemon, and no restart of a clean exit',
      fn: async function neverGivesUp() {
        const text = await readFile(UNIT, 'utf8',);
        expect(sectionLines({ text, section: 'Unit', },),).toContain('StartLimitIntervalSec=0',);
        const service = sectionLines({ text, section: 'Service', },);
        expect(service.some((line,) => line.startsWith('ExecStartPre=',),),).toBe(false,);
        expect(service,).not.toContain('Restart=always',);
      },
    },),
  ],
},);

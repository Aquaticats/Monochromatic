import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 The unit file this package keeps; the installed copy in `~/.config/systemd/user` is a copy of it.
 */
const UNIT = join(import.meta.dirname, '..', 'systemd', 'hardware-error-watch.service',);

/**
 The `key=value` lines of one section of a unit file, in order.
 
 @param text - the unit file
 
 @param section - the section name without brackets
 
 @returns the lines of that section that hold an assignment

 @example
 ```ts
 sectionLines({ text, section: 'Service', },);
 ```
 */
function sectionLines({
  text,
  section,
}: Readonly<{
  text: string;
  section: string;
}>): readonly string[] {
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
  name: 'hardware-error-watch.service',
  children: [
    it({
      name: 'starts the watcher from this checkout with the node on the user manager\'s PATH',
      fn: async function starts() {
        const service = sectionLines({
          text: await readFile(UNIT, 'utf8',),
          section: 'Service',
        },);
        expect(service,).toContain(
          'ExecStart=/usr/bin/env node %h/Monochromatic/package/hardware-error/watch/src/bin/watch.ts',
        );
      },
    },),
    it({
      name: 'never reaches a permanent failed state: no start limit, and a restart after a failure rather than after a clean stop',
      fn: async function retries() {
        const text = await readFile(UNIT, 'utf8',);
        expect(sectionLines({ text, section: 'Unit', },),).toContain('StartLimitIntervalSec=0',);
        const service = sectionLines({ text, section: 'Service', },);
        expect(service,).toContain('Restart=on-failure',);
        expect(service,).toContain('RestartSec=30',);
        expect(service,).not.toContain('Restart=always',);
      },
    },),
    it({
      name: 'ships with no optional command set, so no root-only source is assumed',
      fn: async function noOptionalCommand() {
        const text = await readFile(UNIT, 'utf8',);
        // A commented example is allowed; an active assignment is not, because it would run a command.
        expect(text.split('\n',).filter(function isActive(line,) {
          return line.startsWith('Environment=HARDWARE_ERROR_WATCH_',);
        },),).toEqual([],);
      },
    },),
    it({
      name: 'starts at login through the default target, which is what enable acts on',
      fn: async function enabled() {
        expect(sectionLines({
          text: await readFile(UNIT, 'utf8',),
          section: 'Install',
        },),).toContain('WantedBy=default.target',);
      },
    },),
  ],
},);

import { readBufferLine, } from './buffer-lines.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 One line of this machine's ring buffer, built the way `print_time` in `kernel/printk/printk.c` formats a
 record's own stamp (`"[%5lu.%06lu]"`), from the captured `_SOURCE_MONOTONIC_TIMESTAMP` of the same record in
 the journal: 2550 seconds and 381148 microseconds since boot.
 */
const STAMPED_LINE = '[ 2550.381148] clocksource: Watchdog remote CPU 2 read timed out';

await describe({
  name: readBufferLine.name,
  children: [
    it({
      name: 'reads the kernel\'s stamp off the line\'s start and answers the text the journal\'s record of that line holds',
      fn: async function reads() {
        const line = readBufferLine(STAMPED_LINE,);
        expect(line.found,).toBe(true,);
        if (!line.found) return;
        expect(line.value.sinceBootUsec,).toBe(2_550_381_148,);
        expect(line.value.text,).toBe('clocksource: Watchdog remote CPU 2 read timed out',);
      },
    },),
    it({
      name: 'answers absence for a line the command printed without a stamp, so that line is dated by the read',
      fn: async function unstamped() {
        expect(readBufferLine('clocksource: Watchdog remote CPU 2 read timed out',).found,).toBe(false,);
        expect(readBufferLine('[ 2550.38114] clocksource: x',).found,).toBe(false,);
      },
    },),
    it({
      name: 'reads a stamp whose seconds are wider than the padding the kernel writes, which an uptime of ten thousand seconds prints',
      fn: async function wider() {
        const line = readBufferLine('[12000.000001] mce: [Hardware Error]: CPU 3: Machine Check: 0 Bank 13: be00000000000000',);
        expect(line.found,).toBe(true,);
        if (!line.found) return;
        expect(line.value.sinceBootUsec,).toBe(12_000_000_001,);
        expect(line.value.text,).toBe('mce: [Hardware Error]: CPU 3: Machine Check: 0 Bank 13: be00000000000000',);
      },
    },),
  ],
},);

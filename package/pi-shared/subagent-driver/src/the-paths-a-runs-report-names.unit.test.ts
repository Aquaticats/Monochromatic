/**
 The paths one run's report holds: which run of its text names a file inside the scratch folder, and which names no place the
 clearing may move anything from.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { pathsTheReportNames, } from '../dist/final/node/index.mjs';

await describe({
  name: pathsTheReportNames.name,
  children: [
    it({
      name: 'reads the paths a report holds inside its marks, and leaves the punctuation around them out',
      fn: async () => {
        expect(pathsTheReportNames({
          reportText: 'The check log is `logs/a.txt`, and again (logs/b-2.log), "logs/c_d/e" here.\n',
        },),).toEqual([
          'logs/a.txt',
          'logs/b-2.log',
          'logs/c_d/e',
        ],);
      },
    },),
    it({
      name: 'reads a path a sentence ends on, without the full stop that ends the sentence',
      fn: async () => {
        expect(pathsTheReportNames({ reportText: 'The whole check set is in logs/a.txt.\n', },),)
          .toEqual(['logs/a.txt',],);
      },
    },),
    it({
      name: 'reads no bare file name, which is no path relative to the folder',
      fn: async () => {
        expect(pathsTheReportNames({ reportText: 'The measurements are in `measurements.txt`, and the report is `report.md`.\n', },),)
          .toEqual([],);
      },
    },),
    it({
      name: 'reads each path once when the report names it more than once',
      fn: async () => {
        expect(pathsTheReportNames({ reportText: '`logs/a.txt` holds the check, and `logs/a.txt` is the whole set.\n', },),)
          .toEqual(['logs/a.txt',],);
      },
    },),
    it({
      name: 'reads no path that would name a place outside the folder',
      fn: async () => {
        expect(pathsTheReportNames({
          reportText: '`/etc/passwd`, `../escape/a.txt`, `logs/../a.txt`, `//host/a/b` and `~/temp/a.txt` are named.\n',
        },),).toEqual([],);
      },
    },),
    it({
      name: 'reads a path the report ends on a separator as the folder it names',
      fn: async () => {
        expect(pathsTheReportNames({ reportText: 'Everything under `logs/deep/` stays.\n', },),)
          .toEqual(['logs/deep',],);
      },
    },),
    it({
      name: 'leaves out every full stop and separator a path ends with, and reads a long run of them once',
      fn: async () => {
        expect(pathsTheReportNames({ reportText: 'It stopped in logs/a.txt/...\n', },),)
          .toEqual(['logs/a.txt',],);
        /**
         A run that ends on a letter, so none of its full stops may be left out and each could start the search again.
         */
        const text = `logs/${'.'.repeat(300_000,)}a`;
        /**
         The processor time used before the search, in microseconds.
         */
        const before = process.cpuUsage();
        expect(pathsTheReportNames({ reportText: text, },),).toEqual([text,],);
        /**
         What the search used, which is seconds when it starts again at each character and a few milliseconds when it does not.
         */
        const { user, } = process.cpuUsage(before,);
        expect(user,).toBeLessThan(1_000_000,);
      },
    },),
  ],
},);

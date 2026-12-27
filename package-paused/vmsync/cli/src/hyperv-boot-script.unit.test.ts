/**
 The Hyper-V boot script keeps `$` and an apostrophe in a path literal.

 `buildHypervBootScript` hands its text to PowerShell, where a double-quoted
 string expands `$` and `` ` ``. Every interpolated name and path must therefore
 be a single-quoted literal with its apostrophes doubled. The path fixture uses
 `$` and `'`, both valid characters in a user folder name on Windows.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { buildHypervBootScript, } from '../dist/final/node/index.mjs';

/** Path with a dollar sign and an apostrophe, both valid in a Windows user folder. */
const PATH_WITH_DOLLAR_AND_APOSTROPHE = String.raw`C:\Users\O'Brien$home\AppData\Local\vmsync\alpine\base.vhdx`;

/** VM name `bootHyperv` builds from a VM called alpine. */
const HV_NAME = 'vmsync-alpine';

/** 4 GiB in bytes, as `parseMemoryToBytes('4G')` returns. */
const MEMORY_BYTES = 4 * 1_073_741_824;

/** CPU count from the fixture config. */
const CPUS = 4;

await describe({
  name: buildHypervBootScript.name,
  children: [
    it({
      name: 'quotes the vhdx path as a single-quoted PowerShell literal with apostrophes doubled',
      fn: async () => {
        const script = buildHypervBootScript({
          hvName: HV_NAME,
          memoryBytes: MEMORY_BYTES,
          vhdxPath: PATH_WITH_DOLLAR_AND_APOSTROPHE,
          cpus: CPUS,
        },);

        expect(script,).toContain(
          String.raw`-VHDPath 'C:\Users\O''Brien$home\AppData\Local\vmsync\alpine\base.vhdx'`,
        );
        expect(script,).not.toContain('-VHDPath "',);
      },
    },),

    it({
      name: 'quotes every VM name operand and the switch name as single-quoted literals',
      fn: async () => {
        const script = buildHypervBootScript({
          hvName: HV_NAME,
          memoryBytes: MEMORY_BYTES,
          vhdxPath: PATH_WITH_DOLLAR_AND_APOSTROPHE,
          cpus: CPUS,
        },);

        expect(script,).toContain(`-Name '${HV_NAME}'`,);
        expect(script,).toContain(`-VMName '${HV_NAME}'`,);
        expect(script,).toContain('-SwitchName \'Default Switch\'',);
        expect(script,).toContain(`-MemoryStartupBytes ${String(MEMORY_BYTES,)}`,);
        expect(script,).toContain(`-Count ${String(CPUS,)}`,);
        expect(script,).not.toContain(`-Name "${HV_NAME}"`,);
      },
    },),

    it({
      name: 'quotes a name holding a dollar sign and an apostrophe as data',
      fn: async () => {
        const script = buildHypervBootScript({
          hvName: 'vmsync-$alpine\'s',
          memoryBytes: MEMORY_BYTES,
          vhdxPath: PATH_WITH_DOLLAR_AND_APOSTROPHE,
          cpus: CPUS,
        },);

        expect(script,).toContain('-Name \'vmsync-$alpine\'\'s\'',);
      },
    },),
  ],
},);

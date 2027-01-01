import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readMachineCheckTree, } from './machine-check-tree.ts';
import { recordedHost, } from '../test-host.ts';

/**
 One CPU's machine-check tree, recorded the way this machine's sysfs publishes it at 2026-11-29T05:50: the
 switches, a bank mask, and the AMD threshold tree's `umc_0/dram_ecc` block with its counter at zero.
 */
const ONE_CPU: Readonly<Record<string, string>> = {
  '/sys/mc/machinecheck0/check_interval': '300\n',
  '/sys/mc/machinecheck0/ignore_ce': '0\n',
  '/sys/mc/machinecheck0/dont_log_ce': '0\n',
  '/sys/mc/machinecheck0/print_all': '0\n',
  '/sys/mc/machinecheck0/bank0': 'ffffffffffffffff\n',
  '/sys/mc/machinecheck0/bank4': '0\n',
  '/sys/mc/machinecheck0/umc_0/dram_ecc/error_count': '0\n',
  '/sys/mc/machinecheck0/umc_0/dram_ecc/threshold_limit': '4095\n',
  '/sys/mc/machinecheck0/umc_0/misc_umc/error_count': '0\n',
  '/sys/mc/machinecheck0/load_store/load_store/error_count': '0\n',
};

await describe({
  name: '',
  children: [
    describe({
      name: readMachineCheckTree.name,
      children: [
        it({
          name: 'reads the switches, the bank masks and every block counter',
          fn: async function walks() {
            const host = recordedHost(ONE_CPU,);
            const walk = await readMachineCheckTree({
              tree: host.tree,
              root: '/sys/mc',
            },);
            expect(walk.present,).toBe(true,);
            expect(walk.cpus,).toBe(1,);
            expect(walk.state.checkIntervalSeconds,).toBe(0x3_00,);
            expect(walk.state.ignoreCorrected,).toBe(false,);
            expect(walk.state.dontLogCorrected,).toBe(false,);
            expect(walk.counters.map(function toName(reading,) {
              return reading.name;
            },),).toEqual([
              'cpu0/load_store/load_store',
              'cpu0/umc_0/dram_ecc',
              'cpu0/umc_0/misc_umc',
            ],);
          },
        },),
        it({
          name: 'names a bank whose mask disables every subevent',
          fn: async function disabledBank() {
            const host = recordedHost(ONE_CPU,);
            const walk = await readMachineCheckTree({
              tree: host.tree,
              root: '/sys/mc',
            },);
            expect(walk.disabledBanks,).toEqual(['machinecheck0/bank4',],);
          },
        },),
        it({
          name: 'reports a tree that is not there as absent, not as a machine with no machine checks',
          fn: async function absentTree() {
            const host = recordedHost({},);
            const walk = await readMachineCheckTree({
              tree: host.tree,
              root: '/sys/mc',
            },);
            expect(walk.present,).toBe(false,);
            expect(walk.counters,).toEqual([],);
          },
        },),
        it({
          name: 'says the kernel is not reporting corrected errors when ignore_ce is set',
          fn: async function ignoredCorrected() {
            const host = recordedHost({
              ...ONE_CPU,
              '/sys/mc/machinecheck0/ignore_ce': '1\n',
            },);
            const walk = await readMachineCheckTree({
              tree: host.tree,
              root: '/sys/mc',
            },);
            expect(walk.state.ignoreCorrected,).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);

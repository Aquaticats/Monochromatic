/**
 Making one Linux machine on a Hyper-V host: a differencing child disk on the
 read-only base, a cloud-init seed ISO carrying a key of this machine's own, a
 generation 2 machine with the processors and memory asked, its identifier
 written into the host note at once, and a deadline task when the create names
 `--delete-after`.

 @module
 */

export {
  HYPER_V_DESTROY_SCRIPT_FILE,
  HYPER_V_DISK_FILE,
  HYPER_V_SEED_FILE,
} from './create-facts.ts';
export {
  ensureMachineKeypair,
  seedIsoBytes,
  writeHostBinary,
} from './create-local-files.ts';
export {
  createMachineScript,
  deadlineDestroyScript,
  parseCreatedMachineId,
  parseStartedMachineMac,
  startMachineScript,
} from './create-scripts.ts';
export {
  createHyperVMachine,
  hyperVNotesOnHost,
} from './create-machine.ts';

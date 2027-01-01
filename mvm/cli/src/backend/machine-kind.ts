/**
 The kind of machine a job runs in: a container on a host that offers one, or a
 virtual machine only when the job declares a need only a virtual machine meets.

 A job that writes no need runs in a container; a job that declares one of
 {@link VIRTUAL_MACHINE_NEEDS} runs only on a virtual machine.

 @module
 */

//region Names

/**
 The kind of machine a job runs on.
 */
export type MachineKind = 'container' | 'virtual-machine';

/**
 A need only a virtual machine meets: its own kernel or kernel modules,
 `/dev/kvm`, a graphics card, Podman inside the job, or a system call a
 container's kernel lacks.
 */
export type VirtualMachineNeed =
  | 'container-kernel-missing-system-call'
    | 'graphics-card'
    | 'kernel-modules'
    | 'kvm'
    | 'nested-podman'
    | 'own-kernel';

/**
 Every need a job may declare, in the order a refusal lists them.
 */
export const VIRTUAL_MACHINE_NEEDS: readonly VirtualMachineNeed[] = [
  'own-kernel',
  'kernel-modules',
  'kvm',
  'graphics-card',
  'nested-podman',
  'container-kernel-missing-system-call',
];

//endregion Names

//region Kinds

/**
 Whether `value` names a virtual-machine need.

 @param value - candidate word

 @returns whether the word is one of {@link VIRTUAL_MACHINE_NEEDS}

 @example
 ```ts
 isVirtualMachineNeed('kvm'); // true
 isVirtualMachineNeed('graphics'); // false
 ```
 */
export function isVirtualMachineNeed(value: string,): value is VirtualMachineNeed {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = VIRTUAL_MACHINE_NEEDS;
  return known.includes(value,);
}

/**
 Validates every declared need against {@link VIRTUAL_MACHINE_NEEDS}.

 @param needs - words a caller declared

 @returns the validated needs

 @throws Error when a word is not a virtual-machine need

 @example
 ```ts
 validateVirtualMachineNeeds(['kvm']); // ['kvm']
 ```
 */
export function validateVirtualMachineNeeds(
  needs: readonly string[] = [],
): readonly VirtualMachineNeed[] {
  return needs.map(function check(need,) {
    if (!isVirtualMachineNeed(need,)) {
      throw new Error(
        `unknown machine need "${need}": declare one of ${VIRTUAL_MACHINE_NEEDS.join(', ',)}, or none to run in a container`,
      );
    }
    return need;
  },);
}

/**
 The machine kind a job's declared needs ask for.

 @param needs - needs the job declared, empty when none

 @returns `virtual-machine` when any need was declared, otherwise `container`

 @example
 ```ts
 machineKindForNeeds([]); // 'container'
 machineKindForNeeds(['kvm']); // 'virtual-machine'
 ```
 */
export function machineKindForNeeds(
  needs: readonly VirtualMachineNeed[] = [],
): MachineKind {
  return (needs.length === 0)
    ? 'container'
    : 'virtual-machine';
}

//endregion Kinds

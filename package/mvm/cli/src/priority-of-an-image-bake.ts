/**
 How little of a busy machine an image bake may take from the work beside it.

 Nobody waits for a bake: the create that starts one goes on with the plain image. So a bake gets only what everything
 else leaves over, which costs it nothing on an idle machine.

 The weight has to be set in two places. The unit covers what mvm and `podman build` do themselves. Podman runs each
 step of a build in a group beside the unit (`crun-buildah-<id>.scope`), which the weight of the unit does not reach
 (seen with rootless Podman on 2026-12-23), so the steps get theirs through `--cpu-shares`.

 @module
 */

/**
 The `systemd-run` words that put a bake's unit behind everything else on the machine, for processor and disk.
 */
export const LOWEST_PRIORITY_OF_A_BAKE_UNIT: readonly string[] = [
  '--property=CPUWeight=idle',
  '--property=IOWeight=1',
];

/**
 The least share `podman build --cpu-shares` passes on, which the kernel turns into the processor weight 1 of 10,000.
 */
export const LOWEST_CPU_SHARES = '2';

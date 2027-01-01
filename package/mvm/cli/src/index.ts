/**
 Library API for the mvm ephemeral VM manager.
 
 VM lifecycle ({@link create}, {@link clone}, {@link destroy},
 {@link destroyAll}, {@link list}, {@link update}), command execution
 ({@link exec}, {@link run}), file transfer ({@link pushFile}, {@link pullFile}),
 image registry, and per-VM metadata, plus the backend registry
 ({@link selectBackend}, {@link resolveBackendKind}, {@link BACKENDS})
 selecting the libvirt or Hetzner backend.
 The `mvm` executable lives in `./cli.ts`.
 
 @module
 */

export * from './agent-command.ts';
export * from './backend/hosts/index.ts';
export * from './backend/utm/index.ts';
/**
 Hetzner API paging and action reads, exposed for built-artifact verification.

 @internal
 */
export {
  fetchAllPages,
  POLL_INTERVAL_MS,
  readAction,
  waitForAction,
} from './backend/hetzner/api.ts';
/**
 The wait that ends an accepted delete, exposed for built-artifact verification.

 @internal
 */
export {
  deleteActionsTimeoutMessage,
  waitForDeleteActions,
  type DeletedServer,
  type UnfinishedDelete,
} from './backend/hetzner/delete-wait.ts';
/**
 Hetzner resource calls, exposed for built-artifact verification.

 @internal
 */
export {
  createServer,
  deleteServer,
  getMvmServerByName,
} from './backend/hetzner/api-resources.ts';
/**
 Hetzner configuration readers, exposed for built-artifact verification.

 @internal
 */
export {
  DATA_DIR_ENV,
  hetznerDataDir,
  requireToken,
  resolveLocations,
  serverTypeOverride,
  validateHetznerName,
} from './backend/hetzner/config.ts';
/**
 Hetzner image resolution, exposed for built-artifact verification.

 @internal
 */
export { resolveHetznerImage, } from './backend/hetzner/images.ts';
/**
 Hetzner creation with location fallback, exposed for built-artifact verification.

 @internal
 */
export { createWithFallback, } from './backend/hetzner/lifecycle.ts';
/**
 Hetzner clone through a snapshot, exposed for built-artifact verification.

 @internal
 */
export { hetznerClone, } from './backend/hetzner/lifecycle.ts';
/**
 Hetzner server-type selection, exposed for built-artifact verification.

 @internal
 */
export {
  cheapestType,
  chooseServerTypeName,
  NOT_SIZED,
  resolveCheapestServerType,
  resolveServerType,
  type ChosenServerType,
} from './backend/hetzner/server-types.ts';
/**
 The line a Hetzner create prints about the machine it takes, exposed for
 built-artifact verification.

 @internal
 */
export {
  describeChosenMachine,
  describeChosenSize,
} from './backend/hetzner/size-line.ts';
/**
 The Hetzner server-type rules a size request is judged by, exposed for
 built-artifact verification.

 @internal
 */
export {
  refusalFor,
  typesThatFit,
} from './backend/hetzner/server-type-fit.ts';
/**
 The Hetzner hourly price read, exposed for built-artifact verification.

 @internal
 */
export {
  hourlyPriceOfType,
  NOT_OFFERED,
  priceCurrency,
} from './backend/hetzner/server-type-price.ts';
/**
 The words a Hetzner server type is described in, exposed for built-artifact
 verification.

 @internal
 */
export {
  describeServerType,
  describeTypeHour,
  orderServerTypes,
} from './backend/hetzner/server-type-words.ts';
/**
 The Hetzner size listing, exposed for built-artifact verification.

 @internal
 */
export { hetznerSizes, } from './backend/hetzner/sizes.ts';
/**
 The account's pricing header, exposed for built-artifact verification.

 @internal
 */
export { getPricing, } from './backend/hetzner/api-resources.ts';
export type { HetznerAction, } from './backend/hetzner/types.ts';
export type { HetznerPricing, } from './backend/hetzner/types.ts';
export type { HetznerServerType, } from './backend/hetzner/types.ts';
/**
 Hetzner SSH and scp argument builders, exposed for built-artifact verification.

 @internal
 */
export {
  scpPullArgs,
  scpPushArgs,
  sshBaseOpts,
  sshExecArgs,
} from './backend/hetzner/ssh.ts';
/**
 OVHcloud configuration, pricing, sizing, lifecycle and API exports, exposed for
 built-artifact verification: the blocks live in the module named here, which this
 entry re-exports because the blocks' own doc and the names they hold belong together and
 this file is at its `eslint/max-lines` budget.

 @internal
 */
export * from './backend/ovh/exports-for-built-artifact-verification.ts';
/**
 OVHcloud image selection, exposed for built-artifact verification.

 @internal
 */
export { resolveImage, } from './backend/ovh/images.ts';
/**
 The shape every size listing shares, exposed for built-artifact verification.

 @internal
 */
export {
  LISTED_SIZES,
  NOT_TAKEN_MARK,
  TAKEN_MARK,
} from './backend/sizes-listing.ts';
/**
 The local guest's allocation, exposed for built-artifact verification.

 @internal
 */
export {
  describeGuestAllocation,
  guestAllocation,
  guestOfImage,
  type GuestAllocation,
  reactosMemoryNotes,
} from './guest-allocation.ts';
/**
 The local backend's size listing, exposed for built-artifact verification.

 @internal
 */
export { sizes, } from './sizes.ts';
export * from './backend/run-report/exports-for-built-artifact-verification.ts';
export * from './backend/beam/exports-for-built-artifact-verification.ts';
export * from './backend/exports-for-built-artifact-verification.ts';
export * from './backend/price-lists/index.ts';
export * from './backend/asks-each-place-in-turn/index.ts';
export * from './backend/machine-kind.ts';
export * from './backend/libvirt/run-commit-command-stream.ts';
export * from './backend/libvirt/run-commit-port.ts';
export * from './backend/libvirt/run-commit-templates.ts';
export type {
  RunCommitAttempt,
  RunCommitCreateRequest,
  RunCommitPort,
} from './backend/run-commit/port.ts';
export { runCommitWithPorts, } from './backend/run-commit/run-commit-core.ts';
export * from './backend/run-owned-machines.ts';
export * from './backend/process-owner.ts';
export * from './backend/end-with-process.ts';
export * from './backend/create-timeout.ts';
export {
  declareThatThisProgramRunsItsOwnWorkers,
  printBackgroundMessages,
  scriptOfThisProgramsWorkers,
  startDetachedProcess,
  writeBackgroundMessage,
} from './backend/background-process.ts';
export { computerMark, } from './backend/computer-mark.ts';
export type { RunCommitOutcome, } from './backend/run-commit/run-commit-outcome.ts';
export * from './backend/route-failure.ts';
export * from './backend/local-container-toolchain.ts';
export * from './backend/podman/index.ts';
export * from './backend/beam-container/index.ts';
export * from './backend/gcloud-run/index.ts';
export * from './backend/gcloud-run/offers.ts';
export * from './backend/gcloud/gone-run-machine-sweep-when.ts';
export * from './backend/container-routes/index.ts';
export {
  createProviderRecordStore,
  DEFAULT_RECORD_IO,
  isProviderRecord,
  isRecordProviderName,
  NO_PROVIDER_RECORD,
  PROVIDER_RECORD_VERSION,
  PROVIDER_RECORDS_DIR_ENV,
  PROVIDER_RECORDS_FOLDER_NAME,
  ProviderRecordExistsError,
  providerRecordPath,
  providerRecordsDir,
  RECORD_PROVIDER_NAMES,
  type ProcessStartAnswer,
  type ProviderName,
  type ProviderRecord,
  type RecordProviderName,
  type ProviderRecordIo,
  type ProviderRecordIoOverrides,
  type ProviderRecordState,
  type ProviderRecordStore,
} from './backend/provider-records.ts';
export * from './backend/local-resources.ts';
export * from './backend/registry.ts';
export * from './backend/size-request.ts';
export * from './leftover-removal.ts';
/**
 The backend-neutral ephemeral run helper, exposed for built-artifact
 verification with a recording stand-in for its backend operations.

 @internal
 */
export {
  ephemeralRun,
  type EphemeralOps,
} from './backend/ephemeral-run.ts';
/**
 Hetzner exec and ephemeral run, exposed for built-artifact verification.

 @internal
 */
export { hetznerRun, } from './backend/hetzner/exec.ts';
export type {
  Backend,
  BackendKind,
  BackendMeta,
  CreatedMachine,
  DestroyReading,
  DestroyTarget,
  Leftover,
  LeftoverKind,
  RunOutcome,
  SizesAnswer,
  SizesRequest,
} from './backend/types.ts';
export * from './branch-scan-additions.ts';
export * from './branch-scan-addresses.ts';
export * from './branch-scan-characters.ts';
export * from './branch-scan-identifiers.ts';
export * from './branch-scan-kept-listings-on-main.ts';
export * from './branch-scan-kept-listings.ts';
export * from './branch-scan-keys.ts';
export * from './branch-scan-live-listing.ts';
export * from './branch-scan-live-names.ts';
export * from './branch-scan-main.ts';
export * from './branch-scan-projects-and-accounts.ts';
export * from './branch-scan-report.ts';
export * from './branch-scan-tree.ts';
export * from './branch-scan-what-a-branch-adds.ts';
export * from './branch-scan.ts';
/**
 The plain CachyOS Server Edition image and its per-level choice, exposed for
 built-artifact verification.

 @internal
 */
export * from './cachyos-server-edition.ts';
export * from './clone.ts';
/**
 The cloud-init user-data generators and the guest agent drop-in path, exposed
 for built-artifact verification.

 @internal
 */
export {
  createSeedIso,
  templateUserData,
} from './cloud-init.ts';
/**
 The systemd drop-in paths mvm writes for the guest agent, exposed for
 built-artifact verification.

 @internal
 */
export {
  GUEST_AGENT_COMMAND_OOM_DROP_IN_PATH,
  GUEST_AGENT_DROP_IN_PATH,
  GUEST_AGENT_BAKE_GATE_DROP_IN_PATH,
  GUEST_BAKE_READY_MARKER_PATH,
  vmAutologin,
} from './cloud-init-init-systems.ts';
/**
 Folder and size constants exposed for built-artifact verification.

 @internal
 */
export * from './constants-exposed-for-built-artifact-verification.ts';
export * from './create.ts';
export * from './destroy.ts';
/**
 The libvirt domain definition generator, exposed for built-artifact
 verification.

 @internal
 */
export { domainXml, } from './domain-xml.ts';
export * from './exec.ts';
/**
 The two ssh exec functions, exposed for built-artifact verification: the input
 a guest command reads and the words it is given are read there, and a test of
 them needs no machine.

 @internal
 */
export { sshExec as hetznerSshExec, } from './backend/hetzner/ssh.ts';
/**
 The OVHcloud ssh exec function, exposed for built-artifact verification.

 @internal
 */
export { sshExec as ovhSshExec, } from './backend/ovh/ssh.ts';
export * from './file-transfer-route.ts';
export * from './file-transfer.ts';
export * from './fixed-image-templates.ts';
export * from './fixed-image-template-removal.ts';
/**
 Download progress display, exposed for built-artifact verification of the
 poller's end when a stream fails.

 @internal
 */
export { writeWithProgress, } from './download-progress.ts';
/**
 The folder a scan's Git reads run in, found from the folder the scan was started in
 without asking Git, exposed for built-artifact verification.

 @internal
 */
export * from './folder-git-reads-run-in.ts';
export * from './guest-exec-errors.ts';
export * from './guest-exec.ts';
export * from './guest-file-retry.ts';
export * from './guest-file-transfer.ts';
export * from './host-guest-file-transfer.ts';
/**
 The ISO 9660 writer used for cloud-init seed images, exposed for
 built-artifact verification.

 @internal
 */
export { createIso, } from './iso9660.ts';
export * from './incomplete-listing.ts';
export * from './libvirt-errors.ts';
export * from './libvirt-tools.ts';
export * from './list.ts';
/**
 Terminal rendering exposed for checks against the same bundled provider registry.

 @internal
 */
export { printListing, } from './list-command.ts';
/**
 What `mvm destroy` does with its parsed arguments, exposed for built-artifact tests.

 @internal
 */
export { runDestroy, } from './destroy-command.ts';
/**
 Ending listed machines one at a time, exposed for the MCP destroy tool and built-artifact tests.

 @internal
 */
export { destroyListedMachines, } from './destroy-listed-machines.ts';
export * from './listing-states.ts';
export * from './machines-of-round.ts';
export * from './meta.ts';
export * from './meta-errors.ts';
export * from './network-mode.ts';
export * from './backend/rented-machine-refusals.ts';
export * from './guest-family-devices.ts';
export * from './name-the-guest.ts';
export * from './qcow2-backing-file.ts';
export * from './reactos-boot-iso.ts';
export * from './reactos-builds.ts';
export * from './reactos-command-file.ts';
export * from './reactos-first-logon-cd.ts';
export * from './reactos-guest-files.ts';
export * from './reactos-shell.ts';
export * from './reactos-templates.ts';
export * from './reactos-image-files.ts';
export * from './reactos-template-removal.ts';
export * from './machine-disks-and-their-backing-files.ts';
export * from './screen-mode.ts';
export * from './reactos-device-slots.ts';
export * from './screenshot.ts';
export {
  createExecMarker,
  type ExecMarker,
} from './exec-shell.ts';
export { machineFolder, } from './vm-folder.ts';
export { writeCacheFileIntoPlace, } from './write-cache-file-into-place.ts';
export * from './template-reactos.ts';
export * from './reactos-bake-failure.ts';
/**
 The move of the images an earlier mvm left in the data folder into the account's
 cache folder, exposed for built-artifact verification.

 @internal
 */
export * from './move-images-into-the-cache-folder.ts';
/**
 What a Flatpak running libvirt and QEMU can see of the images folder, exposed for
 built-artifact verification.

 @internal
 */
export * from './flatpak-image-access.ts';
/**
 The XDG cache folder rule, exposed for built-artifact verification.

 @internal
 */
export { userCacheHome, } from './user-cache-home.ts';
/**
 The existence probe, exposed for built-artifact verification.

 @internal
 */
export * from './path-exists.ts';
export * from './registry.ts';
export * from './registry-image-file-names.ts';
/**
 The image registry's own resolver, exposed under a distinct name because the
 OVHcloud backend exports a `resolveImage` too.

 @internal
 */
export { resolveImage as resolveRegistryImage, } from './registry.ts';
export * from './run.ts';
/**
 Credential names read from the encrypted store, exposed for built-artifact
 verification.

 @internal
 */
export {
  type CredentialStoreReader,
  CREDENTIAL_NAMES_BY_BACKEND,
  credentialStoreFailureText,
  credentialValueOf,
  forgetStoredCredentials,
  loadBackendCredentials,
  NO_CREDENTIAL_STORE_FAILURE,
  NO_CREDENTIAL_VALUE,
} from './backend/credentials-from-the-store.ts';
export * from './session-daemon.ts';
export * from './session-daemon-fallback.ts';
export * from './libvirt-session-policy/memory.ts';
export * from './session-daemon-question.ts';
/**
 The retry of a start the unit name refuses, and the constants it schedules by,
 exposed for built-artifact verification: its own clock is handed in, so a case
 runs the policy on a clock it controls.

 @internal
 */
export * from './session-daemon-retry.ts';
export * from './spawn-errors.ts';
/**
 Host command runner, exposed for built-artifact verification.

 @internal
 */
export { spawn, } from './spawn.ts';
/**
 The definition each template bake writes for the machine that bakes it, exposed for
 built-artifact verification: each builder takes the bake's own arguments and no network
 word, so a test of what a bake defines runs no machine.

 @internal
 */
export * from './template-definition.ts';
/**
 The image downloads and the template cache, exposed for built-artifact
 verification.

 @internal
 */
export {
  downloadIfMissing,
  ensureImage,
  ensureWinFsp,
  refreshImage,
  refreshVirtioWin,
} from './image.ts';
export {
  ensureTemplate,
  refreshTemplate,
} from './template.ts';
export * from './dev-tools-exports.ts';
export { ensureLinuxTemplate, } from './template-linux.ts';
/**
 The Windows Autounattend answer file generator, exposed for built-artifact
 verification: a test reads the desktop image's unattended settings without
 starting a machine.

 @internal
 */
export {
  createAutounattendIso,
  generateAutounattend,
} from './autounattend.ts';
/**
 The desktop image's unattended setting names and counts, exposed for
 built-artifact verification.

 @internal
 */
export * from './autounattend-desktop.ts';
/**
 The VirtioFS installer a Windows bake runs in its guest, exposed for
 built-artifact verification.

 @internal
 */
export { installVirtioFs, } from './template-windows.ts';
/**
 The Windows template VirtIO verification phase, exposed for built-artifact
 verification: it boots the guest once with a throwaway VirtIO disk before moving
 the boot disk to VirtIO.

 @internal
 */
export { verifyVirtioBoot, } from './template-windows-virtio.ts';
/**
 The Windows dev-tools layer recipe, pins and template bake, exposed for
 built-artifact verification.

 @internal
 */
export * from './windows-dev-tools.ts';
export * from './update.ts';
/**
 Guest agent readiness and shutdown waits, exposed for built-artifact verification.

 @internal
 */
export * from './vm-sizes.ts';
export * from './virsh-wait.ts';
export * from './wait-for-a-linux-template-bake.ts';
export * from './guest-disk-writes.ts';
export * from './wait-for-a-guest-to-shut-down.ts';
export * from './shut-down-a-windows-bake-machine.ts';
/**
 The virsh wrapper, exposed for built-artifact verification.

 @internal
 */
export * from './virsh-exports.ts';

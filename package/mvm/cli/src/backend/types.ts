/**
 Backend abstraction shared by every mvm provider.
 
 A {@link Backend} is a record of the VM operations the CLI and MCP server
 dispatch to. The local libvirt path, the Hetzner Cloud path and the OVHcloud
 Public Cloud path each export one. Method shapes match the existing standalone functions exactly, so the
 libvirt backend is a pure re-wiring of them.
 
 @module
 */

import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import type { GcloudMachineType, } from './gcloud/types.ts';
import type { ExecResult, } from '../exec.ts';
import type { VmInfo, } from '../list.ts';
import type { NetworkMode, } from '../network-mode.ts';
import type { ScreenMode, } from '../screen-mode.ts';
import type { OsFamily, } from '../registry.ts';
import type { RunMachineSize, } from './run-report/machine-facts.ts';
import type { RunUsage, } from './run-report/run-usage.ts';
import type {
  MachineKind,
  VirtualMachineNeed,
} from './machine-kind.ts';
import type { RentalKind, } from './rental-kind.ts';

//region Backend kind

/**
 The word typed for the virtual provider that asks this computer, Beam, Google
 Cloud and the places added later in turn.

 @example
 ```ts
 const word: string = AUTO_BACKEND_KIND;
 ```
 */
export const AUTO_BACKEND_KIND = 'auto';

/**
 Discriminant naming each supported provider.
 Extended as backends land (Hyper-V, Apple Virtualization, more clouds).
 
 @example
 ```ts
 const kind: BackendKind = 'hetzner';
 ```
 */
export type BackendKind =
  | 'aws'
    | 'beam'
    | 'beam-container'
    | 'gcloud'
    | 'gcloud-run'
    | 'hetzner'
    | 'hyper-v'
    | 'libvirt'
    | typeof AUTO_BACKEND_KIND
    | 'ovh'
    | 'podman'
    | 'utm'
    | 'windows-sandbox';

//endregion Backend kind

//region What remains behind

/**
 One kind of thing `leftovers` names, each with its own command that removes it.

 @example
 ```ts
 const kind: LeftoverKind = 'run-commit-template';
 ```
 */
export type LeftoverKind =
  | 'aws-kept'
    | 'aws-left-by-create'
    | 'host-leftover'
    | 'iap-nat-pair'
    | 'machine-folder'
    | 'run-commit-template'
    | 'stored-image';

/**
 One leftover a backend names, rendered with the command that removes its kind.

 @example
 ```ts
 const entry: Leftover = { backend: 'libvirt', display: 'left-over  /home/me/.local/share/mvm/vms/left-over', kind: 'machine-folder', name: 'left-over' };
 ```
 */
export type Leftover = {
  /**
   Backend whose command really removes this entry.
   */
  readonly backend: BackendKind;
  /**
   Kind of leftover, naming the removal path its hint takes.
   */
  readonly kind: LeftoverKind;
  /**
   Folder or template name the removing command takes.
   */
  readonly name: string;
  /**
   Description printed before the hint.
   */
  readonly display: string;
  /**
   Host alias the leftover lies on, when it lies on a host computer.
   */
  readonly host?: string;
};

//endregion What remains behind

//region What a machine cost and held

/**
 What a create made, in the words the line it printed uses, so a caller that
 never sees that line (an MCP client) is told the size as well as the name.
 
 @example
 ```ts
 const made: CreatedMachine = { sizeLine: 'size at least 2 vCPUs fits d2-8 (4 vCPUs, ...)' };
 ```
 */
export type CreatedMachine = {
  /**
   Provider that made the machine, when the backend names one: the virtual
   provider sets the concrete provider it landed on.
   */
  readonly provider?: BackendKind;
  /**
   Whether the machine was rented as spot or on-demand, when the backend knows.
   */
  readonly rental?: RentalKind;
  /**
   Whether the machine is a container or a virtual machine, when known.
   */
  readonly machineKind?: MachineKind;
  /**
   Guest operating system family, when the create knows it.
   */
  readonly osFamily?: OsFamily;
  /**
   Size and hourly price facts the create's line named, when the create knows them.
   */
  readonly size?: RunMachineSize;
  /**
   Provider's own name for the machine, when the backend names one.
   */
  readonly providerName?: string;
  /**
   Compute Engine zone of a Google Cloud machine, when known.
   */
  readonly zone?: string;
  /**
   Compute Engine project of a Google Cloud machine, when known.
   */
  readonly project?: string;
  /**
   Sentences about what the machine was made from that a caller should see:
   a ReactOS create names the build, and any build or list that failed. Absent
   when there is nothing to say.
   */
  readonly notes?: readonly string[];
  /**
   Whether the provider holds the worktree template after this create, when the
   create knows more than the listing before it did. Absent keeps that listing's
   answer.
   */
  readonly templatePresent?: boolean;
  /**
   One line naming the size the machine was made with, how much it holds and what
   an hour of it costs, or the empty string for a clone, which keeps the source's
   own size and made no size choice of its own.
   */
  readonly sizeLine: string;
};

/**
 A one-shot run's guest output together with the machine the run made.
 
 @example
 ```ts
 const outcome: RunOutcome = { created: { sizeLine: '...' }, machineGone: true, result: { exitCode: 0, stderr: '', stdout: 'x' } };
 ```
 */
export type RunOutcome = {
  /**
   What the ephemeral machine was made with, before it is destroyed.
   */
  readonly created: CreatedMachine;
  /**
   Whether this run confirmed that the machine it made is gone.

   Absent when the backend did not say, which a caller must read as not
   confirmed, and false when the destroy failed: either way the machine may still
   stand, and a rented one that stands still bills. Before it answered, such a run
   printed the sentence naming that machine and the two commands that end it.

   Optional because a backend outside this package implements `run` too, and one
   that never says leaves a machine whose fate is unknown rather than gone. Every
   backend here says.
   */
  readonly machineGone?: boolean;
  /**
   Captured stdout, stderr, and exit code of the command the guest ran.
   */
  readonly result: ExecResult;
  /**
   Measured usage the guest reported, absent when the run did not measure.
   */
  readonly usage?: RunUsage;
  /**
   Milliseconds the host spent creating the machine, absent when the run did not measure.
   */
  readonly machineCreateMilliseconds?: number;
};

/**
 What a backend's `sizes` answers: the whole listing, one printed line per entry,
 built from the same resolution a create runs so the two cannot disagree.
 
 @example
 ```ts
 const answer: SizesAnswer = { lines: ['* d2-8 (4 vCPUs, ...)  <- the one a create would take'] };
 ```
 */
export type SizesAnswer = {
  /**
   The listing's lines, in the order the command prints them.
   */
  readonly lines: readonly string[];
};

/**
 How a caller asks what a create would take, which is the same set of numbers a
 create takes and nothing else: no name, since nothing is made.
 
 @example
 ```ts
 const ask: SizesRequest = { memoryGiB: 8, vcpus: 2 };
 ```
 */
export type SizesRequest = {
  /**
   Image the create would boot, which decides the disk on this host and which
   sizes on a cloud can boot it.
   */
  readonly image?: string;
  /**
   Needs only a virtual machine meets, or absent to price container offers.
   */
  readonly needs?: readonly VirtualMachineNeed[];
  /**
   Location series or regions the create would try, in fallback order.
   */
  readonly location?: string;
  /**
   Least memory asked for, in gibibytes, or absent when none was asked.
   */
  readonly memoryGiB?: number;
  /**
   The option the calling command parses to name a size outright, or absent
   when it parses none, so a refusal names only the ways that command has.
   */
  readonly overrideFlag?: string;
  /**
   Least disk asked for, in gibibytes, or absent when none was asked.
   */
  readonly diskGiB?: number;
  /**
   Whether only spot or only non-spot machines are listed, or absent for every kind.
   */
  readonly rental?: RentalKind;
  /**
   Size named outright, which makes the size rather than the floors decide.
   */
  readonly serverType?: string;
  /**
   Fewest virtual CPUs asked for, or absent when none was asked.
   */
  readonly vcpus?: number;
};

//endregion What a machine cost and held

//region What a destroy ends

/**
 Which reading of one word a destroy was asked to take: the machine's name, the
 provider's own identifier for it, or the name a Google Cloud `run-commit` was
 given.

 @example
 ```ts
 const reading: DestroyReading = 'id';
 ```
 */
export type DestroyReading = 'id' | 'name' | 'run-name';

/**
 The one word a destroy ends a machine by, and which reading of it the caller
 asked for.

 A destroy takes one word and never two, so a person who typed a word that is
 both a machine's name and another machine's identifier says which reading they
 meant, and a backend that has no identifier for its machines refuses the `id`
 reading instead of ending a machine named like an identifier.

 @example
 ```ts
 const target: DestroyTarget = { by: 'id', word: 'instance-dev' };
 ```
 */
export type DestroyTarget = {
  /**
   Which reading of the word to take, or absent when the caller left the reading
   to the backend.
   */
  readonly by?: DestroyReading;
  /**
   SSH alias of the host computer the machine stands on, when a follow-up
   record routes the call there.
   */
  readonly host?: string;
  /**
   The word as the caller typed it: a machine's name, or its provider identifier
   when `by` is `'id'`.
   */
  readonly word: string;
};

//endregion What a destroy ends

//region Backend operations

/**
 Record of the VM operations a provider implements.
 Every member mirrors the signature of the corresponding standalone function
 in this package; {@link create} additionally accepts cloud-only `serverType` and
 `location` hints that the libvirt backend ignores.
 
 @example
 ```ts
 const backend: Backend = libvirtBackend;
 await backend.create({ name: 'dev-01' });
 ```
 */
export type Backend = {
  /**
   Creates and starts a VM.
   
   @param args - Name, optional image, cloud-only server type / location, and
   the size floors a caller asked for
   
   @returns what the machine was made with, in the words the create's own line
   uses
   */
  readonly create: (args: {
    readonly name: string;
    /**
     Host alias to make the machine on, or absent to ask the one host offering the backend.
     */
    readonly host?: string;
    readonly image?: string;
    /**
     A qcow2 template this host already holds, which the local libvirt backend
     uses as the guest's backing file instead of resolving the image's own
     template; the local `run-commit` port passes its per-worktree template here,
     and every other backend ignores it.
     */
    readonly backingTemplatePath?: string;
    readonly serverType?: string;
    readonly location?: string;
    /**
     The Beam capacity tier pinned by the virtual provider when it chose a priced
     offer, or omitted to try Beam's own spot, shared, performance order.
     */
    readonly cpuTier?: 'performance' | 'shared' | 'spot';
    /**
     After how long the provider deletes the machine whatever happens here, as
     a duration such as `30m` or `1d2h3m4s`; only the Google Cloud backend has
     a provider setting for it, and every other backend refuses it.
     */
    readonly deleteAfter?: string;
    /**
     Process number the machine's record names as its owner: the record stands
     before the provider is asked, and the next command on this provider ends
     the machine once that process is gone.
     */
    readonly endWithProcess?: number;
    /**
     Set for a machine made for one command, which `run` and `run-commit` destroy
     when the command ends. A backend whose provider can end a machine by itself
     gives such a machine an end no command still running meets, so a maker that
     dies without its teardown leaves no machine for good.
     */
    readonly forOneCommand?: boolean;
    /**
     The Google Cloud provisioning model pinned by the virtual provider when it
     chose a priced offer, or omitted to try every priced option.
     */
    readonly provisioningModel?: 'SPOT' | 'STANDARD';
    /**
     The AWS market pinned by the virtual provider when it chose a priced
     offer, or omitted to let the AWS create choose by price.
     */
    readonly awsMarket?: 'on-demand' | 'spot';
    /**
     The machine types of the Google Cloud zone in `location`, as the virtual
     provider's offers read them, so the Google Cloud create does not ask again.
     */
    readonly gcloudZoneTypes?: readonly GcloudMachineType[];
    /**
     Least memory the machine may have, in gibibytes. Absent when the caller
     asked for none, in which case the backend does exactly what it did before
     this option existed.
     */
    readonly memoryGiB?: number;
    /**
     Least disk the machine may have, in gibibytes, or absent when the caller
     asked for none.
     */
    readonly diskGiB?: number;
    /**
     The option the calling command parses to name a size outright, or absent
     when it parses none: `mvm create` passes `--server-type` and a run passes
     nothing, so a refusal names only the ways that command has.
     */
    readonly overrideFlag?: string;
    /**
     Whether only spot or only non-spot machines may be rented, or absent to let
     the backend keep its own order.
     */
    readonly rental?: RentalKind;
    /**
     Needs only a virtual machine meets, or absent to run in a container.
     */
    readonly needs?: readonly VirtualMachineNeed[];
    /**
     Longest a Beam create refused by the account's processor quota waits for
     room, in seconds; absent waits until Beam accepts the request or a signal
     arrives. Other backends ignore it.
     */
    readonly quotaWaitSeconds?: number;
    /**
     Fewest virtual CPUs the machine may have. Absent when the caller asked for
     none.
     */
    readonly vcpus?: number;
    /**
     Whether the guest gets a network device: `user` for QEMU user-mode networking,
     or `none` for a guest with no network device at all. Absent when the caller
     asked for none, in which case the backend does exactly what it did before this
     option existed.

     The libvirt backend builds its guest's definition here and can leave the device
     out; a cloud backend's machine is an instance the provider starts with a network
     interface, so `none` is refused there rather than dropped.
     */
    readonly network?: NetworkMode;
    /**
     Whether a local guest gets a video card that `screenshot` reads; absent, its
     family's default. A rented machine's screen is not reachable from here, so
     `on` is refused on the cloud backends (`rented-machine-refusals.ts`).
     */
    readonly screen?: ScreenMode;
  },) => Promise<CreatedMachine>;

  /**
   Says why this backend cannot make a named image, or answers empty text when it
   can. The virtual provider leaves a backend out of a request on this answer
   before asking it for anything. A backend without this member is asked for
   every image.

   @param args - image the caller named, or empty text for none
   */
  readonly imageRefusal?: (args: { readonly image: string; },) => string;

  /**
   Clones an existing VM into a new one.
   
   @param args - Source VM name, destination VM name, and the size a caller named
   for the clone
   */
  readonly clone: (args: {
    readonly destination: string;
    readonly source: string;
    /**
     Whether the guest gets a network device, as {@link Backend.create} takes it. A
     clone's definition is built from its source's disk and image with the user-mode
     interface every guest got before the switch, so a caller that asks for `none`
     beside a source is refused rather than given a clone that reaches the network.
     */
    readonly network?: NetworkMode;
    /**
     Size a caller named outright for the clone. A clone boots its source
     machine's own disk and keeps that disk's size, so a cloud backend refuses
     this and names the one way a clone's size can be named there; the libvirt
     backend ignores it, as it ignores `--server-type` on every command.
     */
    readonly serverType?: string;
    /**
     Set for a clone made for one command, as {@link Backend.create} takes it.
     */
    readonly forOneCommand?: boolean;
  },) => Promise<void>;

  /**
   Destroys the machine or machines one word names.

   On OVHcloud the word is a name, which ends every machine the project's listing
   holds under it, or a provider identifier, which ends the one machine with that
   identifier; every other backend knows its machines by name alone and refuses
   the identifier reading with a sentence saying why.

   @param args - the word without the mvm- prefix, and which reading of it the
   caller asked for
   */
  readonly destroy: (args: DestroyTarget,) => Promise<void>;

  /**
   Destroys every VM this tool manages.
   */
  readonly destroyAll: () => Promise<void>;

  /**
   Lists managed VMs with their state.

   @param args - optional host alias and abort signal for a backend that reaches hosts
   */
  readonly list: (
    args?: {
      readonly host?: string;
      readonly signal?: AbortSignal;
    },
  ) => Promise<readonly VmInfo[]>;

  /**
   Names the folders under the account's `vms` directory that no machine of this
   backend is behind, and any kept `run-commit` templates it holds, and removes
   nothing.

   A folder can outlive its machine: a destroy that could not undefine a domain,
   a create or a clone that stopped halfway, or a name another program wrote a
   file under. This is what a person reads before removing anything, because a
   folder the backend cannot account for may hold a file somebody still wants,
   and may belong to another backend's machine.
   */
  readonly leftovers: (args?: { readonly host?: string; },) => Promise<readonly Leftover[]>;

  /**
   Removes one kept `run-commit` template that no machine uses, on backends that
   keep one.

   @param args - template name as the backend stores it
   */
  readonly removeTemplate?: (args: { readonly name: string; },) => Promise<void>;

  /**
   Removes one stored image mvm made in a cloud backend, on backends that keep
   one.

   @param args - image name as the backend stores it
   */
  readonly removeImage?: (args: { readonly name: string; },) => Promise<void>;

  /**
   Bakes one dev-tools image in a backend that stores one, run in a unit of its
   own by a create that found no usable image.
   */
  readonly bakeStoredImage?: () => Promise<void>;

  /**
   Bakes one local dev-tools template in a backend that bakes one, run in a
   unit of its own by a create that found no template standing.
   */
  readonly bakeDevToolsTemplate?: () => Promise<void>;

  /**
   Bakes one local Podman dev-tools image in a backend that builds one.

   @param args - system the image prepares
   */
  readonly bakeDevToolsImage?: (args: { readonly system: DevToolsSystem; },) => Promise<void>;

  /**
   Removes one kept Cloud Router and Cloud NAT pair mvm made, on backends that
   keep one.

   @param args - router name as the backend stores it
   */
  readonly removeNetwork?: (args: { readonly name: string; },) => Promise<void>;

  /**
   Runs a command inside a named VM.

   The words are what the caller gave: one word is the whole shell line the
   guest's shell reads, several are words of their own, and the backend that
   knows the guest's shell builds the line.
   
   @param args - Words to run, target VM name, and whether the command may read this process's input
   */
  readonly exec: (args: {
    readonly name: string;
    /**
     SSH alias of the host computer the machine stands on, when a follow-up
     record routes the call there.
     */
    readonly host?: string;
    /**
     Standard error chunk sink, when the caller wants the stream while it runs.
     */
    readonly onStderr?: (chunk: Buffer,) => void;
    /**
     Standard output chunk sink, when the caller wants the stream while it runs.
     */
    readonly onStdout?: (chunk: Buffer,) => void;
    /**
     Abort signal that ends the command when the run is interrupted.
     */
    readonly signal?: AbortSignal;
    /**
     `end` gives the command an input already at its end, which is the default;
     `forward` hands it this process's own standard input. A backend that reaches
     its guest by a route carrying input refuses `forward` rather than ignoring it.
     */
    readonly standardInput?: 'end' | 'forward';
    /**
     Whether a person typed this `exec`, or the MCP tool `exec_in_vm` asked it,
     so a POSIX guest starts where a `run-commit` machine's command worked. MVM's
     own calls leave it out.
     */
    readonly startWhereRunWorked?: boolean;
    readonly words: readonly string[];
  },) => Promise<ExecResult>;

  /**
   Runs a command inside a named VM and passes its standard output and error
   onward as they arrive, on a backend whose route can stream them live.

   @param args - Words to run, target VM name, and abort signal stopping the command when the run is interrupted
   */
  readonly streamExec?: (args: {
    readonly name: string;
    readonly signal?: AbortSignal;
    readonly words: readonly string[];
  },) => Promise<number>;

  /**
   Runs one command line on an ephemeral machine in a checkout of the caller's
   pushed commit, streaming its output and returning its exit code. The Beam,
   Google Cloud, Hyper-V, UTM, libvirt and virtual backends implement it.
   */
  readonly runCommit?: (args: {
    readonly againWhenTakenAway?: boolean;
    readonly asNormalUser?: boolean;
    readonly commit?: string;
    readonly image?: string;
    readonly keepNoDisk?: boolean;
    readonly name?: string;
    readonly host?: string;
    readonly location?: string;
    readonly prefix?: string;
    readonly quotaWaitSeconds?: number;
    /**
     Whether only spot or only non-spot machines may be rented, or absent to let
     each place keep its own order.
     */
    readonly rental?: RentalKind;
    readonly vcpus?: number;
    readonly memoryGiB?: number;
    readonly diskGiB?: number;
    readonly addedNeeds?: readonly string[];
    readonly needs?: readonly VirtualMachineNeed[];
    readonly pull?: readonly string[];
    readonly push?: readonly string[];
    readonly quietReport?: boolean;
    readonly writeMachineName?: string;
    readonly words: readonly string[];
  },) => Promise<{
    readonly exitCode: number;
    readonly machineGone: boolean;
  }>;

  /**
   Creates an ephemeral VM, runs a command, then destroys it.
   
   @param args - Words to run, optional source VM to clone from, and the size
   floors a caller asked for
   
   @returns the command's output and what the machine was made with
   */
  readonly run: (args: {
    readonly from?: string;
    /**
     Image the throwaway machine is made from; absent, the backend's default.
     Refused beside `from`, whose machine is a copy of its source.
     */
    readonly image?: string;
    readonly memoryGiB?: number;
    readonly network?: NetworkMode;
    readonly quotaWaitSeconds?: number;
    /**
     Whether only spot or only non-spot machines may be rented, or absent to let
     each place keep its own order.
     */
    readonly rental?: RentalKind;
    /**
     Needs only a virtual machine meets, or absent to run in a container.
     */
    readonly needs?: readonly VirtualMachineNeed[];
    /**
     Whether the throwaway machine gets a video card, as {@link Backend.create} takes it.
     */
    readonly screen?: ScreenMode;
    readonly vcpus?: number;
    /**
     Whether to wrap the guest command in the on-machine measurement and return what it used.
     */
    readonly measure?: boolean;
    readonly words: readonly string[];
  },) => Promise<RunOutcome>;

  /**
   Prints what a create with the same arguments would take, without making
   anything: the sizes that fit with their whole hourly prices, the one a create
   would take marked, or what this host would allocate.
   
   @param args - the same floors, named size and location a create takes
   
   @returns the listing's lines
   */
  readonly sizes: (args: SizesRequest,) => Promise<SizesAnswer>;

  /**
   Copies a file from the host into a VM.
   
   @param args - VM name, host source path, and guest destination path
   */
  readonly pushFile: (args: {
    readonly name: string;
    /**
     SSH alias of the host computer the machine stands on, when a follow-up
     record routes the call there.
     */
    readonly host?: string;
    readonly hostPath: string;
    readonly guestPath: string;
  },) => Promise<string>;

  /**
   Copies a file out of a VM to the host.
   
   @param args - VM name and guest source path
   */
  readonly pullFile: (args: {
    readonly name: string;
    /**
     SSH alias of the host computer the machine stands on, when a follow-up
     record routes the call there.
     */
    readonly host?: string;
    readonly guestPath: string;
  },) => Promise<Buffer>;

  /**
   Refreshes provider-managed images or templates.

   @param args - whether to renew only what changed
   */
  readonly update: (args?: UpdateArgs,) => Promise<void>;

  /**
   Opens an interactive session to a VM.
   
   @param args - VM name without the mvm- prefix
   */
  readonly shell: (args: { readonly name: string; },) => Promise<void>;
  /**
   Saves a picture of a guest's screen to a file and returns the file's absolute
   path. Only the libvirt backend has it: a rented machine's screen is not
   reachable from here.
   */
  readonly screenshot?: (args: {
    readonly file: string;
    readonly name: string;
    /**
     SSH alias of the host computer the machine stands on, when a follow-up
     call routes through it.
     */
    readonly host?: string;
  },) => Promise<string>;
};

//endregion Backend operations

//region Update options

/**
 Options one backend's update takes.

 @example
 ```ts
 await backend.update({ onlyWhatChanged: true });
 ```
 */
export type UpdateArgs = {
  /**
   Renew only what changed where the backend supports it; absent or false renews
   every image the backend keeps.
   */
  readonly onlyWhatChanged?: boolean;
};

//endregion Update options

//region Backend metadata

/**
 Static metadata describing where a backend can run.
 `platforms` is `'all'` for cloud backends reachable from any OS, or a list of
 supported {@link NodeJS.Platform} values for host-hypervisor backends.
 
 @example
 ```ts
 const meta: BackendMeta = { platforms: ['linux'], description: 'local KVM' };
 ```
 */
export type BackendMeta = {
  /**
   Supported platforms, or `'all'` when any platform can use the backend.
   */
  readonly platforms: readonly NodeJS.Platform[] | 'all';
  /**
   One-line human description for help and diagnostics.
   */
  readonly description: string;
};

//endregion Backend metadata

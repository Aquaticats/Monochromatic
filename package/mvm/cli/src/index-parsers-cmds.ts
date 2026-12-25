/**
 Subcommand parser definitions for the mvm CLI.
 
 Defines individual subcommand parsers that are combined into
 the top-level parser in `index-parsers.ts`.
 
 @module
 */

// TODO: deprecate Optique
import {
  object,
  or,
} from '@optique/core/constructs';
// TODO: deprecate Optique
import { message, } from '@optique/core/message';
// TODO: deprecate Optique
import {
  map,
  multiple,
  optional,
  withDefault,
} from '@optique/core/modifiers';
// TODO: deprecate Optique
import {
  argument,
  command,
  flag,
  option,
} from '@optique/core/primitives';
// TODO: deprecate Optique
import {
  choice,
  integer,
  string,
} from '@optique/core/valueparser';

import { VIRTUAL_MACHINE_NEEDS, } from './backend/machine-kind.ts';
import {
  MINIMUM_MEMORY_GIB,
  MINIMUM_VCPUS,
} from './backend/size-request.ts';
import { deleteAfterOption, } from './index-parsers-delete-after.ts';
import type {
  MvmArgs,
  SubcommandParser,
} from './index-parsers.ts';
import { NETWORK_MODES, } from './network-mode.ts';
import { SCREEN_MODES, } from './screen-mode.ts';

//region Shared value parsers: reusable metavar-labeled string parsers

/**
 TODO: deprecate Optique
 Value parser for VM name arguments, displayed as NAME in help
 */
const name = string({ metavar: 'NAME', },);

/**
 TODO: deprecate Optique
 Shared option parser for `--from SOURCE` cloning flag
 */
const fromOption = optional(
  option(
    '--from',
    string({ metavar: 'SOURCE', },),
    {
      // `run` shares this option and parses no --server-type, so the shared line names
      // only the two floors; the --server-type help says a clone refuses it, and only
      // the commands that parse that option ever show that help.
      description: message`Clone from an existing VM instead of creating fresh; a clone keeps the source's size, so --vcpus and --memory are refused beside it`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--image IMAGE` to select a distro
 */
const imageOption = optional(
  option(
    '--image',
    string({ metavar: 'IMAGE', },),
    {
      description:
        message`Image to use: ubuntu (default), fedora, alpine, windows, windows-desktop, windows-plain, windows-desktop-plain, reactos, or a custom template name; windows and windows-desktop carry the repository's dev tools, windows-plain and windows-desktop-plain are the plain Windows templates without them, windows-desktop is Windows Server 2025 Standard Evaluation with Desktop Experience, and reactos is the newest 64-bit nightly build of ReactOS's master branch, installed the first time a create finds it`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--server-type TYPE`, used by the cloud backends.
 */
const serverTypeOption = optional(
  option(
    '--server-type',
    string({ metavar: 'TYPE', },),
    {
      description:
        message`Server type: the Hetzner server type (e.g. cx23), the OVHcloud flavor name or id (e.g. b3-8), or the Google Cloud machine type (e.g. n4-highcpu-4); a size named here is made exactly as named, and no floor applies to it, so it cannot be combined with --vcpus or --memory; refused beside --from, where a clone's size is named by MVM_OVH_FLAVOR or MVM_HCLOUD_SERVER_TYPE; ignored by the libvirt backend`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--location LOCATION`, used by the cloud backends.
 Accepts a single location or a comma-separated fallback series.
 */
const locationOption = optional(
  option(
    '--location',
    string({ metavar: 'LOCATION', },),
    {
      description:
        message`Use Hetzner locations (fsn1,nbg1), exact OVHcloud project region names (BHS5,GRA11), or Google Cloud zones or regions in order. Defaults to the Hetzner EU locations or the project’s available OVHcloud regions. The libvirt backend ignores this option.`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--vcpus COUNT`, the fewest virtual CPUs a machine may have.
 */
const vcpusOption = optional(
  option(
    '--vcpus',
    integer({
      metavar: 'COUNT',
      min: MINIMUM_VCPUS,
    },),
    {
      description:
        message`Fewest virtual CPUs the machine may have; a libvirt guest gets exactly this many, the Hetzner backend takes the smallest server type with at least this many, and the OVHcloud backend the cheapest size that fits, or the smallest numbers when no hourly price can be read. Omit both this and --memory to be given the default floors of 4 vCPUs and 8 GiB, which every backend honours; writing this number alone leaves the memory floor unset`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--memory GIB`, the least memory a machine may have.
 */
const memoryOption = optional(
  option(
    '--memory',
    integer({
      metavar: 'GIB',
      min: MINIMUM_MEMORY_GIB,
    },),
    {
      description:
        message`Least memory the machine may have, in gibibytes; a libvirt guest gets exactly this much, the Hetzner backend takes the smallest server type with at least this much, and the OVHcloud backend the cheapest size that fits, or the smallest numbers when no hourly price can be read. On OVHcloud the number is compared with the number the catalogue lists for a size, and a size listed with 8 holds 8000 MiB (7.81 GiB), so ask for 9 for a full 8 GiB. Omit both this and --vcpus to be given the default floors of 4 vCPUs and 8 GiB, which every backend honours; writing this number alone leaves the vCPU floor unset`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--quota-wait-seconds SECONDS`, the longest a Beam or Google Cloud create
 refused by the account's processor quota waits for room before failing.
 */
/**
 TODO: deprecate Optique
 Option parser for repeatable `--needs-vm NEED`: the needs only a virtual machine
 meets, which keep the job on virtual machines instead of containers.
 */
const needsVmOption = multiple(
  option(
    '--needs-vm',
    choice(
      VIRTUAL_MACHINE_NEEDS,
      { metavar: 'NEED', },
    ),
    {
      description:
        message`A need only a virtual machine meets, keeping the job on virtual machines instead of containers: own-kernel, kernel-modules, kvm, nested-podman or container-kernel-missing-system-call; repeat for more needs, and omit it to run in a container where a host offers one`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--quota-wait-seconds SECONDS`, the longest a Beam or Google Cloud create
 refused by the account's processor quota waits for room before failing.
 */
const quotaWaitSecondsOption = optional(
  option(
    '--quota-wait-seconds',
    integer({
      metavar: 'SECONDS',
      min: 0,
    },),
    {
      description:
        message`Longest a Beam or Google Cloud create refused by the account's quota waits for room before failing, in seconds; omitted waits until the provider accepts the request or the process receives SIGINT or SIGTERM, and 0 fails at once on the refusal; ignored by other backends`,
    },
  ),
);


/**
 TODO: deprecate Optique
 Option parser for `--network MODE`: the guest's network device, or `none` for a
 guest with no network device at all.
 
 The words come from {@link NETWORK_MODES}, so the option's help, its value parser
 and the refusal a word it does not take earns cannot disagree, and a mode this
 build does not implement is refused naming the ones it does.
 */
const networkOption = optional(
  option(
    '--network',
    choice(
      NETWORK_MODES,
      { metavar: 'MODE', },
    ),
    {
      description:
        message`Whether the guest gets a network device: user (the default) gives it QEMU user-mode networking (SLIRP) for outbound internet access, and none gives it no network device at all, so nothing inside it can reach a network while the guest agent, the serial console and the virtiofs share keep working; libvirt only, because a rented machine always has an interface the provider starts it with`,
    },
  ),
);

/**
 Optional `--screen` for `create` and `run`: whether a local guest gets a video
 card `mvm screenshot` reads.
 */
const screenOption = optional(
  option(
    '--screen',
    choice(
      SCREEN_MODES,
      { metavar: 'MODE', },
    ),
    {
      description:
        message`Whether the guest gets a video card whose picture mvm screenshot saves: on by default for windows and reactos guests, off for Linux guests; libvirt only, and refused beside --from, because a clone keeps its source's setting`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Value parser for individual command tokens after `--`, displayed as COMMAND in help
 */
const commandToken = string({ metavar: 'COMMAND', },);

/**
 TODO: deprecate Optique
 Option parser for `--no-run-report`, which leaves the run report lines off
 standard error for callers that parse that stream.
 */
const noRunReportOption = withDefault(
  flag(
    '--no-run-report',
    {
      description:
        message`Leave the run report lines off standard error, for a caller that parses standard error; the record is still kept`,
    },
  ),
  false,
);

/**
 TODO: deprecate Optique
 Option parser for `--stdin`, which hands the guest's command this process's input.
 Absent unless given, and `false` when absent, so a caller reads one boolean.
 */
const standardInputOption = withDefault(
  flag(
    '--stdin',
    {
      description:
        message`Hand the guest's command this process's standard input, so a command that reads its input can be given one; without it the command reads an input that is already at its end, and a command that reads its input ends at once instead of waiting for input that never comes. Over ssh only: the libvirt backend reaches its guest through the QEMU guest agent, which passes a command no input this host could write to, so that backend refuses this flag`,
    },
  ),
  false,
);

//endregion Shared value parsers

//region Subcommand parsers

/**
 TODO: deprecate Optique
 Parser for `create <name> [--from SOURCE] [--image IMAGE]`
 */
export const createCmd: SubcommandParser = command(
  'create',
  map(
    object({
      name: argument(name,),
      from: fromOption,
      image: imageOption,
      serverType: serverTypeOption,
      deleteAfter: deleteAfterOption,
      location: locationOption,
      needs: needsVmOption,
      network: networkOption,
      quotaWaitSeconds: quotaWaitSecondsOption,
      screen: screenOption,
      vcpus: vcpusOption,
      memory: memoryOption,
    },),
    function toCreateArgs(v,): MvmArgs {
      return {
        cmd: 'create',
        name: v.name,
        ...(((typeof v.deleteAfter) === 'string') ? { deleteAfter: v.deleteAfter, } : {}),
        ...((v.needs
          .length
          === 0) ? {} : { needs: v.needs, }),
        ...(v.from !== undefined ? { from: v.from, } : {}),
        ...(v.image !== undefined ? { image: v.image, } : {}),
        ...(v.serverType !== undefined ? { serverType: v.serverType, } : {}),
        ...(v.location !== undefined ? { location: v.location, } : {}),
        ...(v.network !== undefined ? { network: v.network, } : {}),
        ...(v.quotaWaitSeconds !== undefined ? { quotaWaitSeconds: v.quotaWaitSeconds, } : {}),
        ...(v.screen !== undefined ? { screen: v.screen, } : {}),
        ...(v.vcpus !== undefined ? { vcpus: v.vcpus, } : {}),
        ...(v.memory !== undefined ? { memoryGiB: v.memory, } : {}),
      };
    },
  ),
  { brief: message`Create and start a new VM; a create that writes neither --vcpus nor --memory is given the default floors of 4 vCPUs and 8 GiB`, },
);

/**
 TODO: deprecate Optique
 Parser for `sizes [--vcpus COUNT] [--memory GIB]` -- prints what a create with the
 same arguments would take, without creating anything
 */
export const sizesCmd: SubcommandParser = command(
  'sizes',
  map(
    object({
      image: imageOption,
      serverType: serverTypeOption,
      location: locationOption,
      needs: needsVmOption,
      vcpus: vcpusOption,
      memory: memoryOption,
    },),
    function toSizesArgs(v,): MvmArgs {
      return {
        cmd: 'sizes',
        ...((v.needs
          .length
          === 0) ? {} : { needs: v.needs, }),
        ...(v.image !== undefined ? { image: v.image, } : {}),
        ...(v.serverType !== undefined ? { serverType: v.serverType, } : {}),
        ...(v.location !== undefined ? { location: v.location, } : {}),
        ...(v.vcpus !== undefined ? { vcpus: v.vcpus, } : {}),
        ...(v.memory !== undefined ? { memoryGiB: v.memory, } : {}),
      };
    },
  ),
  { brief: message`Print what a create with the same arguments would take, and what it costs, without making anything; with no numbers it prints the size the default floors of 4 vCPUs and 8 GiB select`, },
);

/**
 TODO: deprecate Optique
 Parser for `shell <name>`
 */
export const shellCmd: SubcommandParser = command(
  'shell',
  map(
    object({ name: argument(name,), },),
    function toShellArgs(v: { readonly name: string; },): MvmArgs {
      return {
        cmd: 'shell',
        ...v,
      };
    },
  ),
  { brief: message`Open a serial console to a running VM`, },
);


/**
 TODO: deprecate Optique
 Parser for `exec [--stdin] <name> -- <words...>` -- run a command in an existing VM

 The words stay words here: the backend that knows the guest's shell builds the
 line it reads, from one word the whole line or from several words of their own.
 */
export const execCmd: SubcommandParser = command(
  'exec',
  map(
    object({
      name: argument(name,),
      standardInput: standardInputOption,
      args: multiple(argument(commandToken,),),
    },),
    function toExecArgs(v: {
      readonly name: string;
      readonly standardInput: boolean;
      readonly args: readonly string[];
    },): MvmArgs {
      return {
        cmd: 'exec',
        name: v.name,
        standardInput: v.standardInput,
        words: v.args,
      };
    },
  ),
  { brief: message`Run a command inside a named VM: one word is the whole shell line the guest reads, several words are that command's words`, },
);

/**
 TODO: deprecate Optique
 Parser for `run [--from SOURCE | --image IMAGE] -- <words...>` -- ephemeral VM

 The words stay words here too, so both commands read a command of several words
 the same way.
 */
export const runCmd: SubcommandParser = command(
  'run',
  map(
    object({
      from: fromOption,
      image: imageOption,
      needs: needsVmOption,
      network: networkOption,
      quotaWaitSeconds: quotaWaitSecondsOption,
      screen: screenOption,
      vcpus: vcpusOption,
      memory: memoryOption,
      noRunReport: noRunReportOption,
      args: multiple(argument(commandToken,),),
    },),
    function toRunArgs(v,): MvmArgs {
      return {
        cmd: 'run',
        words: v.args,
        ...(v.noRunReport ? { quietReport: true, } : {}),
        ...((v.needs
          .length
          === 0) ? {} : { needs: v.needs, }),
        ...(v.from !== undefined ? { from: v.from, } : {}),
        ...(v.image !== undefined ? { image: v.image, } : {}),
        ...(v.network !== undefined ? { network: v.network, } : {}),
        ...(v.screen !== undefined ? { screen: v.screen, } : {}),
        ...(v.quotaWaitSeconds !== undefined ? { quotaWaitSeconds: v.quotaWaitSeconds, } : {}),
        ...(v.vcpus !== undefined ? { vcpus: v.vcpus, } : {}),
        ...(v.memory !== undefined ? { memoryGiB: v.memory, } : {}),
      };
    },
  ),
  { brief: message`Create an ephemeral VM, run a command, then destroy it`, },
);

//endregion Subcommand parsers

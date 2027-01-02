/**
 The `run-commit` subcommand parser: run a command line on a fresh machine in a
 checkout of the caller's pushed commit.

 It lives apart from the other subcommands so neither file grows past what one
 reader can hold, following the file-transfer parsers.

 @module
 */
import {
  object,
} from '@optique/core/constructs';
import { message, } from '@optique/core/message';
import {
  map,
  multiple,
  optional,
  withDefault,
} from '@optique/core/modifiers';
import {
  argument,
  command,
  flag,
  option,
} from '@optique/core/primitives';
import {
  choice,
  integer,
  string,
} from '@optique/core/valueparser';

import {
  VIRTUAL_MACHINE_NEEDS,
} from './backend/machine-kind.ts';
import {
  NO_RENTAL_KIND,
  rentalOfCliOptions,
} from './backend/rental-kind.ts';
import {
  MINIMUM_MEMORY_GIB,
  MINIMUM_VCPUS,
} from './backend/size-request.ts';
import type {
  MvmArgs,
  SubcommandParser,
} from './index-parsers.ts';
import {
  noRunReportOption,
  noSpotOption,
  rentalOption,
} from './index-parsers-run-options.ts';
import { runCommitDiskOption, } from './index-parsers-disk.ts';

/**
 TODO: deprecate Optique
 Value parser for individual command tokens after `--`, displayed as COMMAND in help.
 */
const commandToken = string({ metavar: 'COMMAND', },);

/**
 TODO: deprecate Optique
 Option parser for `--again-when-taken-away`, which runs the command again
 from the beginning on another machine when its provider takes the machine back.
 */
const againWhenTakenAwayOption = withDefault(
  flag(
    '--again-when-taken-away',
    {
      description:
        message`Run the command again from the beginning on another machine when its provider took the machine back or it went away for a reason that is not the command's own; after a second machine is taken away the next is not spot unless --rental spot was asked, and a provider that answers only a status cannot tell the command's own 121 apart from a gone machine; a run that rents no machine and so starts no command, including when a provider did not answer, ends with 120; runs with --backend auto, --backend gcloud, --backend aws and --backend beam, and is refused on backends whose machines nobody takes away`,
    },
  ),
  false,
);

/**
 TODO: deprecate Optique
 Option parser for `--keep-no-disk`, which leaves no disk, snapshot or template
 of the run behind, for a job that rents a machine once.
 */
const keepNoDiskOption = withDefault(
  flag(
    '--keep-no-disk',
    {
      description:
        message`Leave no disk, snapshot or template of this run behind when it ends, including a machine taken away or a run ended early: the machine starts from a fresh disk of the day's image, and a provider that keeps nothing anyway accepts the option unchanged`,
    },
  ),
  false,
);

/**
 TODO: deprecate Optique
 Option parser for `--as-normal-user`, which runs the command as the normal
 account instead of root and leaves the default root.
 */
const asNormalUserOption = withDefault(
  flag(
    '--as-normal-user',
    {
      description:
        message`Run the command line as a normal user account that can use sudo without a password, instead of as root; mvm's own steps before the command still run as root, and the checkout, home and temporary folders belong to the account; the default stays root`,
    },
  ),
  false,
);

/**
 TODO: deprecate Optique
 Option parser for `--commit REVISION`, the commit the machine checks out.
 */
const commitOption = optional(
  option(
    '--commit',
    string({ metavar: 'REVISION', },),
    {
      description:
        message`Commit to run in the checkout, as any revision git rev-parse takes; omitted runs the worktree's HEAD and refuses uncommitted changes; the commit must be pushed to the remote`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--image NAME`, the guest system a run-commit machine boots.
 */
const imageOption = optional(
  option(
    '--image',
    string({ metavar: 'NAME', },),
    {
      description:
        message`Guest system a run-commit machine boots: windows makes a Windows machine under the hyper-v backend; leave out --image for a Linux machine`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--vcpus COUNT`, the fewest virtual CPUs a fresh machine may have.
 */
const vcpusOption = optional(
  option(
    '--vcpus',
    integer({
      metavar: 'COUNT',
      min: MINIMUM_VCPUS,
    },),
    { description: message`Fewest virtual CPUs a fresh machine may have`, },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--memory GIB`, the least memory a fresh Beam machine may have.
 */
const memoryOption = optional(
  option(
    '--memory',
    integer({
      metavar: 'GIB',
      min: MINIMUM_MEMORY_GIB,
    },),
    { description: message`Least memory a fresh machine may have, in gibibytes`, },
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
        message`Longest a Beam or Google Cloud create refused by the account's processor quota waits for room before failing, in seconds; omitted waits until the provider accepts the request or the process receives SIGINT or SIGTERM, and 0 fails at once on the refusal`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for repeatable `--needs NEED`: what the machine must carry
 beyond what the command's words show.
 */
const needsOption = multiple(
  option(
    '--needs',
    string({ metavar: 'NEED', },),
    {
      description:
        message`What the machine must carry beyond what the command's words show: rust (Rust and a C compiler), npm (the repository's npm packages), android (the Android SDK and Java), android-ndk (the Android NDK), pinned-tools (the repository's pinned build tools), java (only the JDK), windows-target (the Windows Rust target and its linker), qml (the Qt QML runtime), desktop (the desktop packages), or a package folder such as package/music-player/android-app; repeat for more, what is named is added to what the command's words ask for, and an unknown name is refused with the list`,
    },
  ),
);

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
        message`A need only a virtual machine meets, keeping the job on virtual machines instead of containers: own-kernel, kernel-modules, kvm, graphics-card, nested-podman or container-kernel-missing-system-call; repeat for more needs, and omit it to run in a container where a host offers one`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for `--write-machine-name FILE`, the file that holds the
 ephemeral machine's name for `mvm exec`.
 */
const writeMachineNameOption = optional(
  option(
    '--write-machine-name',
    string({ metavar: 'FILE', },),
    {
      description:
        message`Write the ephemeral machine's name, as mvm exec takes it and nothing else, to this file: a file left from an earlier run is removed before anything is rented, the file's folder must already exist and be writable, the file appears by a rename once mvm exec can reach the machine, follows a replacement machine, and is removed when the machine is destroyed or stays when the machine is kept`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for repeatable `--pull PATH`: guest files to copy to the
 caller's working folder before the machine is destroyed.
 */
const pullOption = multiple(
  option(
    '--pull',
    string({ metavar: 'PATH', },),
    {
      description:
        message`Copy this guest file to the caller's working folder before the machine is destroyed; repeat for more files, and a relative path starts at the checkout root`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Option parser for repeatable `--push PATH`: local files to put on the machine
 after the checkout stands and before the command starts.
 */
const pushOption = multiple(
  option(
    '--push',
    string({ metavar: 'PATH', },),
    {
      description:
        message`Copy this local file to the machine after the checkout and before the command starts; a bare path goes to that path below the top of the checkout, local=target writes it at the target (write = or \\ in a name as \\= or \\\\), repeat for more files, and a target outside the checkout must lie below /tmp, /var/tmp or /home/ubuntu`,
    },
  ),
);

/**
 TODO: deprecate Optique
 Parser for `run-commit [--name NAME] [--location REGIONS] [--prefix WORDS] [--needs NEED]... [--vcpus COUNT] [--memory GIB] [--needs-vm NEED]... [--write-machine-name FILE] [--pull PATH]... [--push PATH]... -- <words...>`:
 run a command line on a fresh machine in a checkout of the caller's pushed commit.
 */
export const runCommitCmd: SubcommandParser = command(
  'run-commit',
  map(
    object({
      addedNeeds: needsOption,
      againWhenTakenAway: againWhenTakenAwayOption,
      asNormalUser: asNormalUserOption,
      commitOption,
      imageOption,
      keepNoDisk: keepNoDiskOption,
      nameOption: optional(
        option(
          '--name',
          string({ metavar: 'NAME', },),
          {
            description:
              message`Name the persistent template (the local libvirt qcow2 file, Beam's template or Google Cloud's kept boot disk) and the machine's words (unless --prefix also names them): the machine takes the words of --name cut to each place's limit with random digits, and a name too long for a place is shortened there from whole words and a digest of the full name, with one line saying the name it is kept under; omitted derives a stable name from the worktree's folder or branch words and canonical path`,
          },
        ),
      ),
      locationOption: optional(
        option(
          '--location',
          string({ metavar: 'REGIONS', },),
          {
            description:
              message`Regions the aws backend's run-commit machine may be made in, separated by commas; omitted searches every enabled region`,
          },
        ),
      ),
      prefixOption: optional(
        option(
          '--prefix',
          string({ metavar: 'WORDS', },),
          {
            description:
              message`Words naming the ephemeral machine, and the derived template when --name is absent, such as fix-lint; it wins the machine's words over --name, a round's two letters such as qd still work, and omitted uses --name's words or the worktree's folder or branch words; words with no letter or digit are refused`,
          },
        ),
      ),
      needs: needsVmOption,
      quotaWaitSeconds: quotaWaitSecondsOption,
      rental: rentalOption,
      noSpot: noSpotOption,
      vcpus: vcpusOption,
      memory: memoryOption,
      disk: runCommitDiskOption,
      writeMachineName: writeMachineNameOption,
      pull: pullOption,
      push: pushOption,
      noRunReport: noRunReportOption,
      args: multiple(argument(commandToken,),),
    },),
    function toRunCommitArgs(v,): MvmArgs {
      /**
       Rental kind the parsed words ask for, or the no-rental sentinel.
       */
      const rental = rentalOfCliOptions(v,);
      return {
        cmd: 'runCommit',
        words: v.args,
        addedNeeds: v.addedNeeds,
        needs: v.needs,
        ...(v.againWhenTakenAway ? { againWhenTakenAway: true, } : {}),
        ...(v.asNormalUser ? { asNormalUser: true, } : {}),
        ...(v.commitOption === undefined ? {} : { commit: v.commitOption, }),
        ...(v.imageOption === undefined ? {} : { image: v.imageOption, }),
        ...(v.keepNoDisk ? { keepNoDisk: true, } : {}),
        ...(v.nameOption === undefined ? {} : { name: v.nameOption, }),
        ...(v.locationOption === undefined ? {} : { location: v.locationOption, }),
        ...(v.prefixOption === undefined ? {} : { prefix: v.prefixOption, }),
        ...(v.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: v.quotaWaitSeconds, }),
        ...(rental === NO_RENTAL_KIND ? {} : { rental, }),
        ...(v.vcpus === undefined ? {} : { vcpus: v.vcpus, }),
        ...(v.memory === undefined ? {} : { memoryGiB: v.memory, }),
        ...(v.disk === undefined ? {} : { diskGiB: v.disk, }),
        ...((v.noRunReport === true) ? { quietReport: true, } : {}),
        ...(v.writeMachineName === undefined ? {} : { writeMachineName: v.writeMachineName, }),
        pull: v.pull,
        push: v.push,
      };
    },
  ),
  { brief: message`Run a command line on a fresh machine in a checkout of the caller's pushed commit`, },
);

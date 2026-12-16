/**
 One whole gate of the wrapper on a rented machine, from one command.

 This is `native:rented:gate`, and it is the shared rented-machine route made wider (`bin/native-rented-machine.ts`): a
 machine is made when the listing holds no machine of the round's prefix, prepared, given this worktree's full pushed
 commit from its anonymous public remote (or the pushed archive with one line when the remote does not answer), and the
 gate is run on it as the workstation runs it, with the package's three TypeScript checks beside it. A commit that is
 not pushed is refused before a machine is made. The call streams the
 machine's own output and ends with the gate's status. A second machine of the round's prefix is refused, as the shared
 route refuses one, and `destroy <machine>` is the round's own destroy: it ends every machine of that prefix, says which
 end failed and which still stand, and reads the listing again before it says nothing of the prefix is left.

 Every step is told the round's own prefix with `--prefix`, and the machine's name begins with it: no source file is
 edited to run a gate, and a call that gives no prefix is refused before any machine is made. `checks` lays the tree
 down itself from the same full commit or pushed archive, so it is a round's first call on a fresh machine as well as a
 call on a machine a gate has run on.

 The machine is made from the image `bin/native-rented-gate-machine-image.ts` names and gives the reason for, and the call
 prints both that image and the kernel release the machine it made answered, so a reader of one run knows what its
 containers ran on.

 ```sh
 # package/git-policy/cli: the round's two letters and the machine's name, on Beam first; the sample name and the
 # sample prefix word are refused on purpose, so a pasted example reaches no provider
 mise run //package/git-policy/cli:native:rented:gate -- --backend beam --prefix sample sample-r1
 # package/git-policy/cli: the same machine, checks only, while a check is mended
 mise run //package/git-policy/cli:native:rented:gate -- --backend beam --prefix sample checks sample-r1
 # package/git-policy/cli: and this ends every machine of the round's prefix, the machine named among them
 mise run //package/git-policy/cli:native:rented:gate -- --backend beam --prefix sample destroy sample-r1
 # package/git-policy/cli: OVHcloud, whose catalogue names a size the call may pass with --flavor
 mise run //package/git-policy/cli:native:rented:gate -- --backend ovh --prefix sample --flavor c3-16-flex sample-r1
 ```

 A call asks for the size its work needs, eight vCPUs and sixteen gibibytes: OVHcloud through the catalogue flavor
 `c3-16-flex`, which `--flavor` may replace, and Beam and libvirt through `mvm create --vcpus 8 --memory 16`. `--flavor`
 on a backend without named sizes is refused before anything reaches a provider, with the words a person types instead.

 A call that is interrupted says which machine stands and prints the line that deletes it, and so does every call that
 ends: a machine bills by the second until it is destroyed.

 Unapproved and non-final: the owner declares completion.
 */
import {
  caughtValueStack,
} from '@monochromatic-dev/caught-value-core/ts';
import {
  mkdir,
} from 'node:fs/promises';
import {
  resolve,
} from 'node:path';

import {
  FOLDER_MODE,
} from './mvm-guest-bounds.ts';
import {
  type GuestBackend,
  guestBackendWordOf,
  resolveGuestBackend,
} from './mvm-guest-backend.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import {
  deleteRequestOf,
  announceTheMachineOnInterrupt,
} from './native-rented-machine-interrupt-notice.ts';
import {
  rentedGateOptionsOf,
} from './native-rented-gate-options.ts';
import {
  RentedMachineError,
} from './native-rented-machine-error.ts';
import {
  gateMachineCreateWords,
  gateMachineImageLineOf,
  gateMachineKernelLineOf,
  readTheMachinesKernelRelease,
} from './native-rented-gate-machine-image.ts';
import {
  gateFlavorVerdict,
  gateMachineSizeLineOf,
  ovhFlavorInEffect,
} from './native-rented-gate-machine-size.ts';
import {
  prepareTheGate,
  readMachineFile,
  runTheChecks,
  runTheGate,
} from './native-rented-gate-run.ts';
import {
  RENTED_GATE_CHECKS_LOG,
  RENTED_GATE_LOG,
  RENTED_GATE_SAMPLES_FILE,
  RENTED_GATE_TIMELINE,
} from './native-rented-gate-script.ts';
import {
  pushTheGateSnapshot,
} from './native-rented-gate-snapshot.ts';
import {
  DEFAULT_LOG_DIR,
  fetchTheCommitInTheMachine,
  makeTheMachineWhenNoneIsListed,
  prepareTheMachine,
} from './native-rented-machine.ts';
import {
  type RentedCommitSource,
  commitSourceOf,
} from './native-rented-commit-source.ts';
import {
  callTokenOf,
} from './native-rented-machine-log-names.ts';
import {
  destroyTheMachinesOfTheRound,
} from './native-rented-machine-destroy-of-the-round.ts';
import {
  gateTailOf,
  notRunControlLinesOf,
  pidNamespaceControlLinesOf,
  pidNamespaceControlsRan,
  stageLinesOf,
} from './native-rented-gate-summary.ts';
import {
  checksAnswerLinesOf,
  gateVerdictOf,
} from './native-rented-gate-verdict.ts';

/**
 The variable `mvm` reads a machine's size from, which this call sets for its own create and for nothing else.
 */
const FLAVOR_VARIABLE = 'MVM_OVH_FLAVOR';

/**
 How many of a failed gate's own last lines a call prints.
 */
const FAILED_GATE_TAIL_LINES = 40;

/**
 The worktree this script runs in, found from its own folder so a call never depends on the directory it was started in.
 */
const WORKTREE_ROOT: string = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 Run one call of a rented gate and answer the status it ends with.

 @param argv - the words after the script's path

 @returns the gate's own exit status, and for a `destroy` the status the round's destroy answers: zero only when the
 listing it read after the destroys named no machine of the round's prefix

 @throws RentedMachineError when the call cannot go on, which names the machine and what a person does next

 @example
 ```ts
 // The sample machine name is refused before any call reaches a provider, so a pasted example rents nothing.
 const status = await main({ argv: ['gate', 'sample-r1'] });
 ```
 */
export async function main({
  argv,
  root = WORKTREE_ROOT,
  commitSource,
}: {
  readonly argv: readonly string[];
  readonly root?: string;
  readonly commitSource?: RentedCommitSource;
},): Promise<number> {
  /**
   What this call was asked for.
   */
  const options = rentedGateOptionsOf({ argv, },);
  /**
   The words after the step, which is where a flag stands on every guest driver's own line.
   */
  const afterStep = argv[0] === options.step ? argv.slice(1,) : argv;
  /**
   The backend this call drives, read before anything reaches a provider.

   The word is read from a line that begins with the step, because that is the shape every guest driver's own flag reader
   takes: a call that wrote `--backend ovh destroy <machine>` is read here as the same call, and the size beside it is this
   script's own flag, which its own reader takes wherever it stands.
   */
  const backend = resolveGuestBackend({
    raw: guestBackendWordOf({ argv: [
      options.step,
      ...afterStep,
    ], },),
    env: process.env,
  },);
  /**
   The verdict on `--flavor`, which on a backend without named sizes is refused before anything reaches a provider and
   names what a person types instead.
   */
  const flavorVerdict = gateFlavorVerdict({
    backend,
    ...(options.flavor === undefined ? {} : { flavor: options.flavor, }),
  },);
  if (flavorVerdict.kind === 'refused')
    throw new RentedMachineError(flavorVerdict.problem,);
  /**
   The size this call's create takes on OVHcloud, which `mvm` reads out of its own environment and this call sets for
   itself alone: a call that named no flavor keeps a flavor the environment already set, and otherwise asks for the
   size the gate's work needs.
   */
  if (backend.kind === 'ovh') {
    /**
     What the environment held for `MVM_OVH_FLAVOR` before this call set it, absent when it named none.
     */
    const inheritedFlavor = process.env[FLAVOR_VARIABLE];
    process.env[FLAVOR_VARIABLE] = ovhFlavorInEffect({
      ...((inheritedFlavor === undefined) || (inheritedFlavor === '') ? {} : { environmentFlavor: inheritedFlavor, }),
      ...(options.flavor === undefined ? {} : { flavor: options.flavor, }),
    },);
  }
  /**
   The machine this call names and the folder its logs go in.
   */
  const chosen: GuestFacts = {
    name: options.name,
    logDir: DEFAULT_LOG_DIR,
  };
  await mkdir(
    chosen.logDir,
    {
      recursive: true,
      mode: FOLDER_MODE,
    },
  );
  if (options.step === 'destroy') {
    // The round's own destroy, and not one name: a gate call names one machine, and another machine of the round's prefix
    // left by an interrupted call or a second name typed beside it bills beside it until every name of the prefix is
    // ended (`bin/native-rented-machine-destroy-of-the-round.ts`).
    return await destroyTheMachinesOfTheRound({
      chosen,
      backend,
    },);
  }
  // The commit source is decided before any machine is made: an unpushed commit is refused here, and a remote that
  // does not answer answers the old archive push with one line.
  /**
   The commit source this call uses, fetched from its remote or pushed as an archive.
   */
  const source = commitSource ?? await commitSourceOf({ root, },);
  if (source.kind === 'push')
    console.error(`git-policy rented gate: ${source.reason}`,);
  /**
   The watch every interrupt of this call is answered by, taken away as this call ends.
   */
  using _watch = announceTheMachineOnInterrupt({
    name: chosen.name,
    removeWords: backend.mvmArgumentWords,
  },);
  /**
   Whether this call made the machine, which the first line a person reads says.
   */
  const madeNow = await makeTheMachineWhenNoneIsListed({
    chosen,
    backend,
    createWords: gateMachineCreateWords({ backend, },),
  },);
  if (madeNow)
    console.error(`git-policy rented gate: '${chosen.name}' is made at ${gateMachineSizeLineOf({
      backend,
      ovhFlavor: process.env[FLAVOR_VARIABLE] ?? '',
    },)}`,);
  // What the machine is, said before anything is built on it: the image this backend's gate call makes its machine from,
  // and, once the machine answers, the kernel it boots. A provider moves a catalogue image without asking, so the second
  // line is a measurement and not a promise.
  console.error(gateMachineImageLineOf({
    backend,
    name: chosen.name,
  },),);
  // The shared preparation comes first, because the gate's own pieces stand on it: the same account, the same Git, the
  // same Rust toolchain, and the fixture filesystem the crate's controls ask for.
  await prepareTheMachine({
    chosen,
    backend,
  },);
  await prepareTheGate({
    chosen,
    backend,
  },);
  console.error(gateMachineKernelLineOf({ release: await readTheMachinesKernelRelease({
    chosen,
    backend,
  },), },),);
  if (source.kind === 'fetch')
    console.error(`git-policy rented gate: checking out commit ${source.commit} on '${chosen.name}'`,);
  /**
   The source after the machine tried the fetch: a failed fetch becomes the archive path with its one reason line.
   */
  const preparedSource: RentedCommitSource = ((source.kind === 'fetch') && !(await fetchTheCommitInTheMachine({
    chosen,
    backend,
    fetched: source,
    callToken: callTokenOf(),
  },)))
    ? {
      kind: 'push',
      reason: `the machine could not fetch commit ${source.commit} from the remote, so this call pushes the worktree snapshot as before`,
    }
    : source;
  if ((source.kind === 'fetch') && (preparedSource.kind === 'push'))
    console.error(`git-policy rented gate: ${preparedSource.reason}`,);
  if (preparedSource.kind === 'push')
    await pushTheGateSnapshot({
      chosen,
      backend,
      root,
    },);
  /**
   The status the gate's own program exited with.
   */
  const status = options.step === 'checks'
    ? await runTheChecks({
      chosen,
      backend,
      checksDeadlineSeconds: options.checksDeadlineSeconds,
      ...(preparedSource.kind === 'fetch' ? { fetchedCommit: preparedSource, } : {}),
    },)
    : await runTheGate({
      chosen,
      backend,
      checksDeadlineSeconds: options.checksDeadlineSeconds,
      ...(preparedSource.kind === 'fetch' ? { fetchedCommit: preparedSource, } : {}),
    },);
  /**
   The three files only a `gate` call's own script writes, or nothing for a `checks` call.

   A machine a gate has run on still holds that run's log, its samples and its timeline, so a `checks` call that read
   them would print another run's stages and another run's status as this call's: what such a call has of its own is its
   three checks' log, and that is all it reads.
   */
  const gate = options.step === 'gate'
    ? {
      /**
       The gate's own log, as the machine wrote it, which the report and a failed run's own tail are both read from.
       */
      log: await readMachineFile({
        chosen,
        backend,
        path: RENTED_GATE_LOG,
      },),
      /**
       The machine's samples, whose memory readings and container names the report needs.
       */
      samples: await readMachineFile({
        chosen,
        backend,
        path: RENTED_GATE_SAMPLES_FILE,
      },),
      /**
       The machine's step marks, which the report's status line is read with when the log holds no end mark.
       */
      timeline: await readMachineFile({
        chosen,
        backend,
        path: RENTED_GATE_TIMELINE,
      },),
    }
    : undefined;
  /**
   The checks' own log, which holds each check's answer and is the one file both steps' scripts write.
   */
  const checksText = await readMachineFile({
    chosen,
    backend,
    path: RENTED_GATE_CHECKS_LOG,
  },);
  // The files' own lengths, so a reader checks a report against them without a second call on the machine. Each is the
  // text this call already holds: a second read would be a second copy of a file that can be 16 MiB or more.
  for (const line of evidenceLinesOf({
    checksText,
    ...(gate === undefined ? {} : { gate, }),
  },))
    console.error(line,);
  if (gate !== undefined) {
    for (const line of stageLinesOf({
      gateText: gate.log,
      samplesText: gate.samples,
      timelineText: gate.timeline,
    },))
      console.log(line,);
    for (const line of pidNamespaceControlLinesOf({ gateText: gate.log, },))
      console.log(line,);
    for (const line of notRunControlLinesOf({ gateText: gate.log, },))
      console.log(line,);
  }
  /**
   What each of the three TypeScript checks answered, which a whole gate's verdict counts as it counts the suite.
   */
  const checks = checksAnswerLinesOf({
    checksText,
    checksDeadlineSeconds: options.checksDeadlineSeconds,
  },);
  for (const line of checks.lines)
    console.log(line,);
  // A run that ended before its first stage is read from its own last lines: the machine may be one a reader no longer
  // has by the time they read the call's output.
  if ((status !== 0) && (gate !== undefined))
    for (const line of gateTailOf({
      gateText: gate.log,
      lines: FAILED_GATE_TAIL_LINES,
    },))
      console.error(`gate log: ${line}`,);
  console.error(`git-policy rented gate: '${chosen.name}' stands with its images and its build folder, so the next call compiles only what changed; delete it with: ${deleteRequestOf({
    name: chosen.name,
    removeWords: backend.mvmArgumentWords,
  },)}`,);
  // A whole gate is green only when all three of its parts are: the gate's own program, the four controls its suite's
  // container cannot run, and the package's three TypeScript checks, whose own answers the lines above print. A `checks`
  // call starts no gate at all, so its answer is the three checks' own: green only when the script that ran them said so
  // and every mark this call read is a zero, which is the same rule without the gate's parts.
  if (gate === undefined)
    return ((status === 0) && checks.everyCheckPassed) ? 0 : 1;
  return gateVerdictOf({
    gateRunStatus: status,
    controlsRan: pidNamespaceControlsRan({ gateText: gate.log, },),
    checksPassed: checks.everyCheckPassed,
  },);
}

/**
 One file of the run's evidence, as this call read it.

 @param path - the file's whole path inside the machine

 @param text - the file's whole text, as the read answered it
 */
type EvidenceText = {
  /**
   The file's whole path inside the machine.
   */
  readonly path: string;
  /**
   The file's whole text.
   */
  readonly text: string;
};

/**
 The sizes of the files one call leaves on the machine, which is what a reader checks a report against.

 @param checksText - the checks' own log, which every call's script writes

 @param gate - the three files a `gate` call's script writes, absent for a `checks` call that made no gate

 @returns one line per file a reader has, naming it and its own length in bytes

 @example
 ```ts
 const lines = evidenceLinesOf({ checksText, gate });
 ```
 */
function evidenceLinesOf({
  checksText,
  gate,
}: {
  readonly checksText: string;
  readonly gate?: {
    readonly log: string;
    readonly samples: string;
    readonly timeline: string;
  };
},): readonly string[] {
  /**
   Each file of this run's evidence, in the order the reader names them: the gate's own first, which only a gate call
   has, then the checks' log, then the samples and the timeline.
   */
  const texts: readonly EvidenceText[] = [
    ...(gate === undefined
      ? []
      : [
        {
          path: RENTED_GATE_LOG,
          text: gate.log,
        },
      ]),
    {
      path: RENTED_GATE_CHECKS_LOG,
      text: checksText,
    },
    ...(gate === undefined
      ? []
      : [
        {
          path: RENTED_GATE_SAMPLES_FILE,
          text: gate.samples,
        },
        {
          path: RENTED_GATE_TIMELINE,
          text: gate.timeline,
        },
      ]),
  ];
  return texts.map(function size(file: EvidenceText,): string {
    /**
     The file's path, which the line names, and its text, whose length the line gives.
     */
    const filePath = file.path;
    /**
     The file's own text.
     */
    const { text, } = file;
    return `${filePath}=${String(text.length,)} bytes`;
  },);
}

if (import.meta.main) {
  try {
    /**
     The words the command line gave this script.
     */
    const argv = process.argv
      .slice(2,);
    process.exitCode = await main({ argv, },);
  }
  catch (error) {
    console.error(caughtValueStack(error,),);
    process.exitCode = 1;
  }
}

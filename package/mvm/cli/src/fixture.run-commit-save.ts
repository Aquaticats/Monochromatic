/**
 One `run-commit` over the local `libvirt` port whose save is real: the
 shutdown request, the wait, and the publishing of the template. The machine
 operations, the guest command and qemu-img are stand-ins, and libvirt is the
 package's stand-in `virsh`.

 Run as a program it does one such run, so a test can interrupt it: the worktree,
 the templates folder and the stand-in's state folder are its three arguments.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  createLibvirtRunCommitPort,
  type CreatedMachine,
  type ExecResult,
  type LibvirtRunCommitOperations,
  type RunCommitAttempt,
  runCommitWithPorts,
} from '../dist/final/node/index.mjs';

/**
 Template name every run of this fixture saves under.
 */
export const SAVED_TEMPLATE_NAME = 'wt-0123456789ab';

/**
 Exit status the stand-in guest command reports.
 */
export const COMMAND_STATUS = 7;

/**
 Text the stand-in conversion publishes.
 */
export const SAVED_TEXT = 'saved from this run';

/**
 Milliseconds the stand-in destroy goes on after switching the machine off, as
 removing its definition and folder does; a wait still looking sees it off.
 */
const DESTROY_REST_MS = 3_000;

/**
 Accepts every name the run makes, as the fixture's names are valid.

 @param name - template or machine name

 @throws Error when the run made an empty name
 */
function acceptName(name: string,): void {
  if (name === '')
    throw new Error('the run made no name',);
}

/**
 Answers the guest command without a guest.

 @returns {@link COMMAND_STATUS}
 */
function guestCommand(): Promise<number> {
  return Promise.resolve(COMMAND_STATUS,);
}

/**
 Answers a command nobody runs in this fixture.

 @returns an empty success
 */
function execNothing(): Promise<ExecResult> {
  return Promise.resolve({
    exitCode: 0,
    stderr: '',
    stdout: '',
  },);
}

/**
 Answers a pull nobody asks for in this fixture.

 @returns no bytes
 */
function pullNothing(): Promise<Buffer> {
  return Promise.resolve(Buffer.from('',),);
}

/**
 Stands in for qemu-img: writes the output file a conversion names.

 @param args - qemu-img arguments, the output path last

 @returns what qemu-img prints for a conversion, which is nothing
 */
async function convert(args: readonly string[],): Promise<string> {
  await writeFile(
    String(args.at(-1,),),
    SAVED_TEXT,
  );
  return '';
}

/**
 Machine operations of one run, over the stand-in's state folder.

 @param state - state folder of the stand-in `virsh`

 @returns a create that defines the machine and a destroy that switches it off
 */
function standInOperations(state: string,): LibvirtRunCommitOperations {
  return {
    create: async function create({ name, }): Promise<CreatedMachine> {
      await mkdir(
        join(
          state,
          'defined',
        ),
        { recursive: true, },
      );
      await writeFile(
        join(
          state,
          'defined',
          `mvm-${name}.xml`,
        ),
        '<domain />',
      );
      return {
        provider: 'libvirt',
        providerName: `mvm-${name}`,
        sizeLine: 'stand-in size',
      };
    },
    // Switches the machine off, as the force-stop of a destroy does.
    destroy: async function destroy({ word, },): Promise<void> {
      await writeFile(
        join(
          state,
          'scenario.json',
        ),
        JSON.stringify({
          domains: [
            {
              name: `mvm-${word}`,
              state: 'shut off',
            },
          ],
        },),
      );
      await wait(DESTROY_REST_MS,);
    },
    exec: execNothing,
    pullFile: pullNothing,
  };
}

/**
 Does one run.

 @param state - state folder of the stand-in `virsh`

 @param templates - folder of the worktree templates

 @param work - clean, pushed worktree the run starts in

 @returns the run's exit status

 @example
 ```ts
 await runAndSave({ state, templates, work });
 ```
 */
export async function runAndSave({
  state,
  templates,
  work,
}: {
  readonly state: string;
  readonly templates: string;
  readonly work: string;
},): Promise<number> {
  /**
   The port with its real stop and publish.
   */
  const port = createLibvirtRunCommitPort({
    diskPathOf: function diskPathInState() {
      return join(
        state,
        'disk.qcow2',
      );
    },
    operations: standInOperations(state,),
    qemuImg: convert,
    templatesDirectory: templates,
  },);
  /**
   The one offer of the run: that port with a guest command that needs no guest.
   */
  const attempt: RunCommitAttempt = {
    create: {},
    port: {
      ...port,
      streamCommand: guestCommand,
    },
    provider: 'libvirt',
  };
  /**
   What the run answered.
   */
  const outcome = await runCommitWithPorts({
    args: {
      name: SAVED_TEMPLATE_NAME,
      words: ['true',],
    },
    attemptsFor: function oneAttempt() {
      return [attempt,];
    },
    root: work,
    validateName: acceptName,
  },);
  return outcome.exitCode;
}

if (import.meta.main) {
  /**
   What the test passed.
   */
  const passed = process.argv
    .slice(2,);
  /**
   State folder, templates folder and worktree, in that order.
   */
  const [state = '', templates = '', work = '',] = passed;
  process.exitCode = await runAndSave({
    state,
    templates,
    work,
  },);
}

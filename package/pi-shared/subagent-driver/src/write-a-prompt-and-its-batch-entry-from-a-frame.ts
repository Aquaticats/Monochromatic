#!/usr/bin/env node
/**
 `write-a-prompt-and-its-batch-entry-from-a-frame`: writes a round's prompt out of one of the three frames the package ships, and the
 batch list of one entry that starts it. See `README.md` for the frames and the options.

 The prompt is written under a dotted name and renamed into place, so a launcher that lists the runs folder never reads half a
 prompt. This command starts nothing: it writes two files and names them.

 @module
 */

import {
  mkdir,
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  env,
} from 'node:process';
import {
  checkRunSettings,
} from './checking-the-values-of-a-run.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { entryOfARound, } from './entry-of-a-rounds-batch-list.ts';
import { batchListNameOf, } from './name-of-a-batch-list.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import {
  requiredText,
} from './required-option-values.ts';
import {
  ROUND_FRAME_NAMES,
  isRoundFrameName,
  promptFromFrame,
} from './frames-of-a-round.ts';
import {
  oldCpuOptionRefusalOf,
} from './minimum-cpu-percent-of-a-run.ts';
import { oldCpuOptionIn, } from './old-cpu-option-words.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';
import { wordCountOf, } from './words-of-a-text.ts';

/**
 The command's command line, for the error message.
 */
const USAGE =
  `write-a-prompt-and-its-batch-entry-from-a-frame --frame=<${ROUND_FRAME_NAMES.join('|')}> --title=<text> --name=<text> --branch=<branch> --body=<file> --report=<file> [--runs-folder=<folder>] [--batch-file=<file>] [--cpu-percent=<n>] [--memory=<size>] [--tasks=<n>] [--wall=<seconds>] [--provider=<name>] [--model=<name>]`;

/**
 The option that names the frame the round belongs to.
 */
const FRAME_OPTION = '--frame=';

/**
 The option that names the round's title.
 */
const TITLE_OPTION = '--title=';

/**
 The option that names the round.
 */
const NAME_OPTION = '--name=';

/**
 The option that names the branch the round's work goes on.
 */
const BRANCH_OPTION = '--branch=';

/**
 The option that names the file holding the round's own sections.
 */
const BODY_OPTION = '--body=';

/**
 The option that names the file holding the round's own report items.
 */
const REPORT_OPTION = '--report=';

/**
 The option that names the folder the runs and their prompts live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the batch list this prompt is written with.
 */
const BATCH_FILE_OPTION = '--batch-file=';

/**
 The option that names the processor share the run's unit gets.
 */
const CPU_OPTION = '--cpu-percent=';

/**
 The option that names the memory the run's unit may hold.
 */
const MEMORY_OPTION = '--memory=';

/**
 The option that names the number of tasks the run's unit may hold.
 */
const TASKS_OPTION = '--tasks=';

/**
 The option that names how long the run may last.
 */
const WALL_OPTION = '--wall=';

/**
 The option that names the provider the run asks for.
 */
const PROVIDER_OPTION = '--provider=';

/**
 The option that names the model the run asks for.
 */
const MODEL_OPTION = '--model=';

/**
 A command line this command cannot use.
 */
class PromptFrameOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'PromptFrameOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw promptFrameOptionsErrorOf('--title is required.',);
 ```
 */
function promptFrameOptionsErrorOf(message: string,): Error {
  return new PromptFrameOptionsError(message,);
}

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the
// only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

/**
 The words this run of the command was given.
 */
const words = argv.slice(2,);

/**
 The value the old `--cpu` option was given, when the command line names it at all, refused before any file is written.
 */
const oldCpu = oldCpuOptionIn({ commandLine: words, },);
if (oldCpu.value !== undefined) {
  throw promptFrameOptionsErrorOf(`${oldCpuOptionRefusalOf({ value: oldCpu.value, },)}\nUsage: ${USAGE}`,);
}

parseCommandLine({
  commandLine: words,
  options: {
    frame: { type: 'string', },
    title: { type: 'string', },
    name: { type: 'string', },
    branch: { type: 'string', },
    body: { type: 'string', },
    report: { type: 'string', },
    'runs-folder': { type: 'string', },
    'batch-file': { type: 'string', },
    'cpu-percent': { type: 'string', },
    memory: { type: 'string', },
    tasks: { type: 'string', },
    wall: { type: 'string', },
    provider: { type: 'string', },
    model: { type: 'string', },
  },
  usage: USAGE,
  errorOf: promptFrameOptionsErrorOf,
},);

/**
 The frame the round belongs to.
 */
const frameGiven = requiredText({
  value: optionIn({
    commandLine: words,
    option: FRAME_OPTION,
  },),
  name: 'frame',
  usage: USAGE,
  errorOf: promptFrameOptionsErrorOf,
},);

if (!isRoundFrameName(frameGiven,)) {
  throw promptFrameOptionsErrorOf(`--frame names no frame this package has: it reads ${ROUND_FRAME_NAMES.join(', ')}.\nUsage: ${USAGE}`);
}

/**
 The folder the runs and their prompts live in.
 */
const runsFolder = optionIn({
  commandLine: words,
  option: RUNS_FOLDER_OPTION,
},) || join(
  homedir(),
  ...DEFAULT_RUNS_FOLDER_IN_HOME,
);

/**
 The processor share the caller named, or empty text when it named none.
 */
const cpuPercentNamed = optionIn({
  commandLine: words,
  option: CPU_OPTION,
},);
/**
 The tasks as the caller wrote them.
 */
const tasksNamed = optionIn({
  commandLine: words,
  option: TASKS_OPTION,
},);
/**
 The wall clock as the caller wrote it.
 */
const wallNamed = optionIn({
  commandLine: words,
  option: WALL_OPTION,
},);
/**
 The memory as the caller wrote it.
 */
const memoryNamed = optionIn({
  commandLine: words,
  option: MEMORY_OPTION,
},);
/**
 The provider as the caller wrote it.
 */
const providerNamed = optionIn({
  commandLine: words,
  option: PROVIDER_OPTION,
},);
/**
 The model as the caller wrote it.
 */
const modelNamed = optionIn({
  commandLine: words,
  option: MODEL_OPTION,
},);
/**
 Every run value the command reads, checked in one place before a prompt or a batch list is written so a list that can only fail is
 never left in the runs folder. The task time limit is left to the batch list's reader and the launcher.
 */
const checked = checkRunSettings({
  values: {
    name: optionIn({
      commandLine: words,
      option: NAME_OPTION,
    },),
    branch: optionIn({
      commandLine: words,
      option: BRANCH_OPTION,
    },),
    runsFolder,
    ...((cpuPercentNamed === '') ? {} : { cpuPercent: cpuPercentNamed, }),
    ...((memoryNamed === '') ? {} : { memory: memoryNamed, }),
    ...((tasksNamed === '') ? {} : { taskCount: tasksNamed, }),
    ...((wallNamed === '') ? {} : { wallSeconds: wallNamed, }),
    ...((providerNamed === '') ? {} : { provider: providerNamed, }),
    ...((modelNamed === '') ? {} : { model: modelNamed, }),
  },
  required: [
    'name',
    'branch',
    'runsFolder',
  ],
  wallRule: 'positive-number',
  taskLimit: { enforce: false, },
  errorOf: promptFrameOptionsErrorOf,
  usage: USAGE,
},);
/**
 The checked values this command writes into its prompt and its batch entry.
 */
const {
  name,
  branch,
  cpuPercent,
  memory,
  provider,
  model,
  taskCount,
  wallSeconds,
} = checked;

/**
 The prompt the frame and the round's own words make.
 */
const prompt = promptFromFrame({
  frame: frameGiven,
  title: requiredText({
    value: optionIn({
      commandLine: words,
      option: TITLE_OPTION,
    },),
    name: 'title',
    usage: USAGE,
    errorOf: promptFrameOptionsErrorOf,
  },),
  name,
  branch,
  body: await readFile(
    requiredText({
      value: optionIn({
        commandLine: words,
        option: BODY_OPTION,
      },),
      name: 'body',
      usage: USAGE,
      errorOf: promptFrameOptionsErrorOf,
    },),
    'utf8',
  ),
  report: await readFile(
    requiredText({
      value: optionIn({
        commandLine: words,
        option: REPORT_OPTION,
      },),
      name: 'report',
      usage: USAGE,
      errorOf: promptFrameOptionsErrorOf,
    },),
    'utf8',
  ),
  checkoutFolder: await checkoutFolderOf({ from: process.cwd(), },),
  home: env.HOME ?? homedir(),
},);

/**
 The prompt's file, which is the one its entry names.
 */
const promptFile = `${name}-prompt.md`;

/**
 Where the prompt is written before its name is given to it.
 */
const dottedPrompt = join(
  runsFolder,
  `.${promptFile}`,
);

// A computer that has started no run yet has no runs folder.
await mkdir(
  runsFolder,
  { recursive: true, },
);
await writeFile(
  dottedPrompt,
  prompt,
  'utf8',
);
await rename(
  dottedPrompt,
  join(
    runsFolder,
    promptFile,
  ),
);

/**
 The entry that starts the run, which names the prompt and only the limits the caller named: a limit the caller left out is the
 launcher's own default, never a number this command invented.
 */
const entry = entryOfARound({
  name,
  branch,
  prompt: promptFile,
  provider: provider ?? '',
  model: model ?? '',
  ...((cpuPercent === undefined) ? {} : { cpuPercent, }),
  ...((taskCount === undefined) ? {} : { tasks: taskCount, }),
  ...((wallSeconds === undefined) ? {} : { wall: wallSeconds, }),
  ...((memory === undefined) ? {} : { memory, }),
});

/**
 The day this prompt was written, which a batch list written without a name is named for.
 */
const writtenOn = new Date()
  .toISOString()
  .slice(
  0,
  10,
  );

/**
 The batch list of one entry, which is named for the round and the day it was written unless the caller names one.
 */
const batchFile = optionIn({
  commandLine: words,
  option: BATCH_FILE_OPTION,
},) || join(
  runsFolder,
  batchListNameOf({
    day: writtenOn,
    batch: name,
  },),
);

/**
 Where the batch list is written before its name is given to it.
 */
const dottedBatch = join(
  runsFolder,
  `.${batchFile.slice(batchFile.lastIndexOf('/') + 1,)}`,
);

await writeFile(
  dottedBatch,
  `${JSON.stringify(
    [entry,],
    undefined,
    2
  )}\n`,
  'utf8',
);
await rename(
  dottedBatch,
  batchFile,
);

process.stdout
  .write(`wrote ${join(
    runsFolder,
    promptFile,
  )} (${String(wordCountOf(prompt,),)} words) and ${batchFile}, a batch of one entry\n`,);

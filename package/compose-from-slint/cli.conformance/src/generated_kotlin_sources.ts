/**
 Runs the compose-from-slint generator for a generated example and copies its Kotlin sources into the
 bench's Compose module, keeping each generated package in its own folder.
 */

import {
  spawn,
} from 'node:child_process';
import {
  cp,
  mkdir,
  readdir,
} from 'node:fs/promises';
import {
  once,
} from 'node:events';
import {
  join,
} from 'node:path';

/**
 Characters of generator output kept in a failure message.
 */
const GENERATOR_OUTPUT_TAIL_LENGTH = 4_000;

/**
 Inputs of one generated example's Compose window.
 */
export type GeneratedCase = {
  /**
   Slint source the Compose window is generated from.
   */
  readonly slintFile: string;
  /**
   Exported Slint component the Compose window is generated for.
   */
  readonly component: string;
  /**
   Kotlin package the generated window belongs to.
   */
  readonly packageName: string;
};

/**
 Takes the Kotlin package of the registry entry that calls one generated example.

 @param entry - fully qualified Compose function name

 @returns the package part before the function name

 @example
 ```ts
 packageNameForEntry({ entry: 'examples.open_pill.OpenPillLabeled' }); // 'examples.open_pill'
 ```
 */
export function packageNameForEntry({ entry, }: {
  readonly entry: string;
},): string {
  /**
   Index of the final dot before the function name.
   */
  const separator = entry.lastIndexOf('.',);
  return entry.slice(
    0,
    separator,
  );
}

/**
 Makes one generated example source folder once per generator input and returns its Kotlin folder.

 @param generator - built compose-from-slint program

 @param generated - generated source folders already produced, keyed by generator inputs

 @param workDir - bench work folder holding generator output

 @param kotlinDir - Compose module source folder receiving the generated Kotlin

 @param generatedCase - Slint source, component and package to generate

 @throws Error when the generator refuses the file or cannot start

 @example
 ```ts
 await prepareGeneratedKotlinSource({ generator, generated, workDir, kotlinDir, generatedCase });
 ```
 */
export async function prepareGeneratedKotlinSource({
  generator,
  generated,
  workDir,
  kotlinDir,
  generatedCase,
}: {
  readonly generator: string;
  readonly generated: Map<string, string>;
  readonly workDir: string;
  readonly kotlinDir: string;
  readonly generatedCase: GeneratedCase;
},): Promise<void> {
  /**
   Key naming one generator input.
   */
  const key = `${generatedCase.slintFile}|${generatedCase.component}|${generatedCase.packageName}`;
  if (generated.has(key,)) return;
  /**
   Output folder receiving the generator's Kotlin and support files.
   */
  const output = join(
    workDir,
    'generated',
    String(generated.size,),
  );
  await mkdir(
    output,
    { recursive: true, },
  );
  await runGenerator({
    generator,
    slintFile: generatedCase.slintFile,
    component: generatedCase.component,
    packageName: generatedCase.packageName,
    output,
  },);
  /**
   Folder under the Compose module receiving the generated Kotlin.
   */
  const copyInto = join(
    kotlinDir,
    'generated',
    String(generated.size,),
  );
  await copyKotlinSources({
    from: output,
    to: copyInto,
  },);
  generated.set(
    key,
    copyInto,
  );
}

/**
 Runs the compose-from-slint generator for one generated example and checks it succeeded.

 @param generator - generator executable path

 @param slintFile - Slint source file

 @param component - exported Slint component

 @param packageName - Kotlin package name

 @param output - folder receiving the generated files

 @throws Error when the generator refuses the file or cannot start

 @example
 ```ts
 await runGenerator({ generator: 'compose-from-slint', slintFile, component: 'OpenPill', packageName: 'examples.open_pill', output });
 ```
 */
async function runGenerator({
  generator,
  slintFile,
  component,
  packageName,
  output,
}: {
  readonly generator: string;
  readonly slintFile: string;
  readonly component: string;
  readonly packageName: string;
  readonly output: string;
},): Promise<void> {
  /**
   Generator child process.
   */
  const child = spawn(
    generator,
    [
      '--slint-file',
      slintFile,
      '--component',
      component,
      '--kotlin-package',
      packageName,
      '--output-folder',
      output,
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Collected generator output for error messages.
   */
  const collected = { text: '', };
  /**
   Collects one stdout chunk of the generator.

   @param chunk - one stdout chunk
   */
  function collectStdout(chunk: Buffer,): void {
    collected.text += chunk.toString();
  }
  /**
   Collects one stderr chunk of the generator.

   @param chunk - one stderr chunk
   */
  function collectStderr(chunk: Buffer,): void {
    collected.text += chunk.toString();
  }
  child.stdout
    .on(
    'data',
    collectStdout,
    );
  child.stderr
    .on(
    'data',
    collectStderr,
    );
  /**
   Arguments of Node's ChildProcess close event.
   */
  const closed = await once(
    child,
    'close',
  );
  /**
   Exit status of the generator process, absent when it ended on a signal.
   */
  const status: unknown = closed[0];
  if (generatorSucceeded(status,)) return;
  throw new Error(`compose-from-slint refused ${slintFile} with status ${String(status)}:\n${collected.text
    .slice(-GENERATOR_OUTPUT_TAIL_LENGTH,)}`,);
}

/**
 Tells whether one generator process ended with status zero.

 @param status - exit status reported by Node's close event

 @returns whether the generator succeeded

 @example
 ```ts
 generatorSucceeded(0); // true
 ```
 */
function generatorSucceeded(status: unknown,): boolean {
  return status === 0;
}

/**
 Copies every generated `.kt` file below one folder to another, keeping subfolders.

 @param from - generated output folder

 @param to - destination under the Kotlin source folder

 @example
 ```ts
 await copyKotlinSources({ from: output, to: join(kotlinDir, 'generated', '0') });
 ```
 */
async function copyKotlinSources({
  from,
  to,
}: {
  readonly from: string;
  readonly to: string;
},): Promise<void> {
  await mkdir(
    to,
    { recursive: true, },
  );
  /**
   Entries directly below the generated source folder.
   */
  const entries = await readdir(
    from,
    { withFileTypes: true, },
  );
  /* oxlint-disable eslint/no-await-in-loop -- each entry is copied once in folder order before Gradle starts. */
  for (const entry of entries) {
    /**
     Source path of this entry.
     */
    const source = join(
      from,
      entry.name,
    );
    /**
     Destination path of this entry.
     */
    const target = join(
      to,
      entry.name,
    );
    if (entry.isDirectory()) {
      await copyKotlinSources({
        from: source,
        to: target,
      },);
    } else if (entry.name
      .endsWith('.kt',)) {
      await cp(
        source,
        target,
      );
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

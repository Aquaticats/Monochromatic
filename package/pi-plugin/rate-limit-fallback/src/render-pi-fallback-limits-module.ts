/**
 Render the module the build step writes, and write it through a rename so a reader that runs at the
 same time sees the old text or the new one and never half of either.
 @module
 */

import {
  mkdir,
  rename,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
} from 'node:path';

//region The pair this module states

/**
 Window and output cap the installed Pi gave a model that declares neither.
 */
export type FallbackLimits = Readonly<{
  contextWindow: number;
  maxTokens: number
}>;

//endregion The pair this module states

//region Numbers as this package spells them

/**
 Number format that groups digits in threes, whose separator this module replaces with the underscore
 this package's sources spell a number with.
 */
const GROUPING_FORMAT = new Intl.NumberFormat(
  'en-US',
  {
    useGrouping: true,
    maximumFractionDigits: 0,
  },
);

/**
 One number as a source literal, grouped as this package's sources spell it.
 
 @param value - positive integer Pi answered with
 
 @returns the digits, an underscore every three places from the right
 
 @throws RangeError when the value is no whole number above zero, which no answer may be
 
 @example
 ```ts
 groupedDigits(128_000); // '128_000'
 ```
 */
function groupedDigits(value: number,): string {
  if (!Number.isInteger(value,))
    throw new RangeError(`A window or output cap must be a whole number, and ${String(value,)} is not.`,);
  if (value <= 0)
    throw new RangeError(`A window or output cap must be above zero, and ${String(value,)} is not.`,);
  /**
   The number as its three-digit groups, which this module re-separates.
   */
  const grouped = GROUPING_FORMAT.format(value,);
  return grouped.replaceAll(
    ',',
    '_',
  );
}

//endregion Numbers as this package spells them

//region Rendering

/**
 The generated module's text, every number in it taken from Pi's answer.
 
 @param limits - the pair Pi gave
 
 @param piVersion - the release that gave it
 
 @param piPackage - the package the answer was read from
 
 @returns TypeScript source for `src/pi-fallback-limits.generated.ts`
 
 @example
 ```ts
 renderGeneratedModule({ limits: { contextWindow: 128_000, maxTokens: 16_384 }, piVersion: '1.7.0', piPackage: '@earendil-works/pi-coding-agent' });
 ```
 */
export function renderGeneratedModule({
  limits,
  piVersion,
  piPackage,
}: {
  readonly limits: FallbackLimits;
  readonly piVersion: string;
  readonly piPackage: string;
},): string {
  return `/**
 Window and output cap the installed Pi gives a model that declares neither, with neither number
 typed by a person.
 
 Written by \`src/generate-pi-fallback-limits.ts\`, which asked ${piPackage} ${piVersion} through
 the public \`ModelRuntime\` that release exports. Git ignores this file: the task
 \`mise run //package/pi-plugin/rate-limit-fallback:generate:pi-fallback-limits\` writes it before the
 build, the type check and the tests read it, and a Pi that cannot answer fails that task with one
 line instead of leaving a stand-in here.
 
 The answer is the same for the same release, so two runs of the task write the same bytes.
 */

/**
 Window the installed Pi gives a model that declares no context window.
 */
export const PI_FALLBACK_CONTEXT_WINDOW = ${groupedDigits(limits.contextWindow,)};

/**
 Output cap it gives that same model.
 */
export const PI_FALLBACK_MAX_TOKENS = ${groupedDigits(limits.maxTokens,)};
`;
}

//endregion Rendering

//region Writing

/**
 Write a module's text through a rename, so no reader meets half of it.
 
 @param text - complete module source
 
 @param outputPath - file the module is written to
 
 @param beforeTheRename - awaited between the partial file holding the whole text and the rename
 that publishes it; the step passes nothing, and the control that runs two writes at once on one
 target passes a meeting point both runs reach before either renames
 
 @throws Error when a folder cannot be made or the file cannot be replaced

 @example
 ```ts
 await writeGeneratedModule({ text, outputPath: 'src/pi-fallback-limits.generated.ts' });
 ```
 */
export async function writeGeneratedModule({
  text,
  outputPath,
  beforeTheRename,
}: {
  readonly text: string;
  readonly outputPath: string;
  readonly beforeTheRename?: () => Promise<void>;
},): Promise<void> {
  await mkdir(
    dirname(outputPath,),
    { recursive: true, },
  );
  /**
   Partial file renamed over the module once its whole text is on disk.
   */
  const partialPath = `${outputPath}.partial`;
  await writeFile(
    partialPath,
    text,
  );
  await beforeTheRename?.();
  await rename(
    partialPath,
    outputPath,
  );
}

//endregion Writing

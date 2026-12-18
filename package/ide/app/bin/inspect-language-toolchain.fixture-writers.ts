// fixture file writers for inspect-language-toolchain.
import {
  mkdir,
  writeFile
} from 'node:fs/promises';
import { join } from 'node:path';

/**
 The write function.

 @internal
 */
export async function write({
  root,
  relative,
  text
}: {
  readonly root: string;
  readonly relative: string;
  readonly text: string
}): Promise< void > {
  /**
   The target value.
   */
  const target = join(
    root,
    relative
  );
  (await mkdir(
    join(
      target,
      '..'
    ),
    { recursive: true }
  ));
  (await writeFile(
    target,
    text
  ));
}
/**
 The offsetOf function.

 @returns The offsetOf result.

 @internal
 */
export function offsetOf({
  text,
  needle,
  within = 0
}: {
  readonly text: string;
  readonly needle: string;
  readonly within?: number
}): number {
  /**
   The index value.
   */
  const index = text.indexOf(needle);
  if (index === (-1)) throw new Error(`fixture text lacks ${  needle}`);
  return Array.from(text.slice(
    0,
    index
  ))
    .length
    + within;
}

/**
 Command-line options of the bench: where the examples are, where pictures and reports go, which font both
 sides draw with, and whether Gradle may use only cached dependencies.
 */

import {
  join,
  resolve,
} from 'node:path';

/**
 Package folder containing `examples/`, `shared/` and `renderer/`.
 */
const PACKAGE_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 Default font path, relative to the package folder.
 */
const DEFAULT_FONT = resolve(
  PACKAGE_ROOT,
  '../../font/roboto-flex/android-res/font/roboto_flex.ttf',
);

/**
 Command options.
 */
export type Options = {
  /**
   Example and fixture roots to walk.
   */
  readonly exampleRoots: readonly string[];
  /**
   Folder where pictures, reports and failure copies are written.
   */
  readonly output: string;
  /**
   Roboto Flex file both sides draw with.
   */
  readonly font: string;
  /**
   Built compose-from-slint program that writes a generated example's Kotlin.
   */
  readonly generator: string;
  /**
   Whether Gradle may use only cached dependencies.
   */
  readonly offline: boolean;
  /**
   Whether the command was asked for usage only.
   */
  readonly help: boolean;
};

/**
 Parses the command line.

 @param argv - arguments after the script name

 @returns resolved options

 @throws Error when an option is unknown or has no value

 @example
 ```ts
 parseOptions(['--examples', 'examples', '--output', 'out']);
 ```
 */
export function parseOptions(argv: readonly string[],): Options {
  /**
   Example or fixture folder arguments in the order given.
   */
  const exampleRoots: string[] = [];
  /**
   Mutable option values while the arguments are walked.
   */
  const values = {
    output: join(
      PACKAGE_ROOT,
      'out',
    ),
    font: DEFAULT_FONT,
    generator: resolve(
      PACKAGE_ROOT,
      '../cli/target/release/compose-from-slint',
    ),
    offline: false,
    help: false,
  };
  for (let index = 0; index < argv.length; index += 1) {
    /**
     Current option word.
     */
    const word = argv[index];
    if ((word === '--examples') || (word === '--fixtures')) {
      /**
       Folder value after this option.
       */
      const value = argv[index + 1];
      if (value === undefined) throw new Error(`${word} needs a folder`,);
      exampleRoots.push(resolve(value,),);
      index += 1;
    } else if (word === '--output') {
      /**
       Folder value after this option.
       */
      const value = argv[index + 1];
      if (value === undefined) throw new Error('--output needs a folder',);
      values.output = resolve(value,);
      index += 1;
    } else if (word === '--font') {
      /**
       File value after this option.
       */
      const value = argv[index + 1];
      if (value === undefined) throw new Error('--font needs a file',);
      values.font = resolve(value,);
      index += 1;
    } else if (word === '--generator') {
      /**
       File value after this option.
       */
      const value = argv[index + 1];
      if (value === undefined) throw new Error('--generator needs a file',);
      values.generator = resolve(value,);
      index += 1;
    } else if (word === '--offline') {
      values.offline = true;
    } else if ((word === '--help') || (word === '-h')) {
      console.log('usage: cli.ts [--examples DIR] [--fixtures DIR] [--output DIR] [--font FILE] [--generator FILE] [--offline]',);
      values.help = true;
    } else {
      throw new Error(`unknown argument: ${String(word)}`,);
    }
  }
  if (exampleRoots.length === 0) exampleRoots.push(join(
    PACKAGE_ROOT,
    'examples',
  ),);
  return {
    exampleRoots,
    output: values.output,
    font: values.font,
    generator: values.generator,
    offline: values.offline,
    help: values.help,
  };
}

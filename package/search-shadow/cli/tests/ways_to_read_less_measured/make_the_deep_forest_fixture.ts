#!/usr/bin/env node
/**
 Makes the fixture the four whole-tree readers were measured on: ten chains of 900 folders, each chain ending in a
 `vendor` folder of Rust files and a `kept` folder of Python files.

 Usage: `node make_the_deep_forest_fixture.ts <folder to create>`

 One fixture serves all four tools, because each of them prints something different over the same shape:

 - `du` prints one line per folder with the folder's whole path, so depth buys bytes: two-character folder names,
   900 levels deep, give paths near 2,700 characters.
 - `tree` prints one line per entry indented by four spaces a level, so a deep folder's files carry an indent of about
   3,600 spaces.
 - `cloc --by-file` prints one line per file with the file's whole path, so a file at the bottom of a chain gives a
   line of about 2,900 characters.
 - `tokei --files` prints a table whose path column is 80 characters wide whatever the path is, so tokei is the one
   tool this fixture's depth buys nothing for, and its measured run is a `--output json --files` one.

 The `vendor` and `kept` folders exist so a measured option that excludes one folder, one extension or one language
 removes a known share of what the tools count.
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  resolve,
} from 'node:path';

/**
 How many chains of folders the fixture holds.
 */
const CHAINS = 10;

/**
 How many folders deep each chain goes.
 */
const DEPTH = 900;

/**
 How many Rust files the `vendor` folder of each chain holds.
 */
const RUST_FILES_PER_CHAIN = 330;

/**
 How many Python files the `kept` folder of each chain holds.
 */
const PYTHON_FILES_PER_CHAIN = 110;

/**
 The length of one file name; the whole path of a file stays under the system's path limit.
 */
const FILE_NAME_LENGTH = 180;

/**
 Radix the running numbers are printed in.
 */
const BASE_36 = 36;

/**
 Width of a folder name in base 36 digits.
 */
const FOLDER_NAME_WIDTH = 2;

/**
 Width of a file's running number in base 36 digits.
 */
const FILE_STEM_WIDTH = 4;

/**
 Characters between one folder's name and the next in a full path: one slash and one name character.
 */
const PATH_STEP_PER_LEVEL = 3;

/**
 Leading slash of an absolute path.
 */
const ROOT_SLASH = 1;

/**
 Slash before a file name.
 */
const FILENAME_SLASH = 1;

/**
 First command-line slot after the script path holding the folder to create.
 */
const TARGET_ARGUMENT = 2;

/**
 Exit status for a missing or malformed usage.
 */
const EXIT_USAGE = 2;

/**
 Folder that receives the Rust files of one chain.
 */
const VENDOR_FOLDER = 'vendor';

/**
 Folder that receives the Python files of one chain.
 */
const KEPT_FOLDER = 'kept';

/**
 Rust file extension.
 */
const RUST_EXTENSION = 'rs';

/**
 Python file extension.
 */
const PYTHON_EXTENSION = 'py';

/**
 The folder name of one level: two characters, base 36, one name per level, so 900 levels stay two characters wide
 and the deepest path stays under the system's path limit.

 @param level - zero-based depth of the folder

 @returns the two-character folder name
 */
function folderNameAt(level: number,): string {
  /**
   Base 36 representation of the level.
   */
  const digits: string = level.toString(BASE_36,);
  return digits.padStart(
    FOLDER_NAME_WIDTH,
    '0',
  );
}

/**
 One file's name: a running number, padding to the fixed length, and the extension the tool recognizes.

 @param index - running number of the file in its folder

 @param extension - file extension without the dot

 @returns the padded file name
 */
function fileNameAt({
  index,
  extension,
}: {
  readonly index: number;
  readonly extension: string;
},): string {
  /**
   Running number in base 36.
   */
  const digits: string = index.toString(BASE_36,);
  /**
   Padded running number inside the file stem.
   */
  const stem: string = `file${digits.padStart(
    FILE_STEM_WIDTH,
    '0',
  )}`;
  /**
   Number of filler letters needed to reach the fixed name length.
   */
  const paddingLength: number = ((FILE_NAME_LENGTH - stem.length) - extension.length) - 1;
  /**
   Filler that pads the name.
   */
  const padding: string = 'n'.repeat(paddingLength,);
  return `${stem}-${padding}.${extension}`;
}

/**
 One file's text: a comment line and a code line, so `tokei` and `cloc` count a code line and a comment line. The
 chain's number is in the text as well as in the name, because `cloc` counts files with identical bytes once.

 @param chain - chain number

 @param index - running number of the file

 @param comment - comment marker of the file's language

 @returns the file's text
 */
function fileContent({
  chain,
  index,
  comment,
}: {
  readonly chain: number;
  readonly index: number;
  readonly comment: string;
},): string {
  return `${comment} file ${chain}-${index}\nconst value${index} = ${index};\n`;
}

/**
 Creates the deep forest under one folder and prints its summary.

 @param targetDirectory - folder to create
 */
async function buildFixture(targetDirectory: string,): Promise<void> {
  /**
   Running counts of folders and files written.
   */
  const totals = {
    folders: 0,
    rustFiles: 0,
    pythonFiles: 0,
  };
  await mkdir(
    targetDirectory,
    { recursive: true, },
  );
  // The deepest path is over 2,700 characters, and every step below is written from where the process stands: the
  // process walks into each folder it makes, one component at a time, and walks back up at the end of the chain.
  process.chdir(targetDirectory,);
  for (let chain = 0; chain < CHAINS; chain += 1) {
    /**
     Chain number in base 36.
     */
    const chainDigits: string = chain.toString(BASE_36,);
    /**
     Name of the chain's top folder.
     */
    const chainName: string = `c${chainDigits}`;
    // oxlint-disable-next-line eslint/no-await-in-loop -- each folder must exist before process.chdir enters it; the loop walks nested directories one step at a time
    await mkdir(chainName,);
    process.chdir(chainName,);
    totals.folders += 1;
    for (let level = 0; level < DEPTH; level += 1) {
      /**
       Name of the folder at this level.
       */
      const levelName: string = folderNameAt(level,);
      // oxlint-disable-next-line eslint/no-await-in-loop -- each folder must exist before process.chdir enters it; the loop walks nested directories one step at a time
      await mkdir(levelName,);
      process.chdir(levelName,);
      totals.folders += 1;
    }
    for (const [folder, extension, count,] of [
      [
        VENDOR_FOLDER,
        RUST_EXTENSION,
        RUST_FILES_PER_CHAIN,
      ],
      [
        KEPT_FOLDER,
        PYTHON_EXTENSION,
        PYTHON_FILES_PER_CHAIN,
      ],
    ] as const) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- each folder must exist before process.chdir enters it
      await mkdir(folder,);
      process.chdir(folder,);
      totals.folders += 1;
      for (let index = 0; index < count; index += 1) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- files are written in the fixture folder the process currently stands in; process.chdir moves after the loop
        await writeFile(
          fileNameAt({
            index,
            extension,
          },),
          fileContent({
            chain,
            index,
            comment: extension === RUST_EXTENSION ? '//' : '#',
          },),
        );
        if (extension === RUST_EXTENSION) {
          totals.rustFiles += 1;
        }
        else {
          totals.pythonFiles += 1;
        }
      }
      process.chdir('..',);
    }
    for (let level = 0; level <= DEPTH; level += 1) {
      process.chdir('..',);
    }
  }
  process.chdir(resolve(targetDirectory,),);
  /**
   Length of the deepest file path the fixture builds.
   */
  const deepestFilePathLength = ((ROOT_SLASH + FOLDER_NAME_WIDTH) + (DEPTH * PATH_STEP_PER_LEVEL))
    + (`/${VENDOR_FOLDER}`.length + FILENAME_SLASH)
    + FILE_NAME_LENGTH;
  console.log(JSON.stringify({
    targetDirectory: resolve(targetDirectory,),
    chains: CHAINS,
    depth: DEPTH,
    folders: totals.folders,
    rustFiles: totals.rustFiles,
    pythonFiles: totals.pythonFiles,
    deepestFilePathLength,
  },),);
}

/**
 Folder to create, taken from the script's first argument.
 */
const targetDirectory = process.argv[TARGET_ARGUMENT];

if (targetDirectory === undefined) {
  console.error('usage: node make_the_deep_forest_fixture.ts <folder to create>',);
  process.exitCode = EXIT_USAGE;
}
else {
  await buildFixture(targetDirectory,);
}

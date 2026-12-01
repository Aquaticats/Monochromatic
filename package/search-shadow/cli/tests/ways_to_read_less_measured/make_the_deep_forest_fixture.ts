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
  mkdirSync,
  writeFileSync,
} from 'node:fs';
import {
  resolve,
} from 'node:path';

/** How many chains of folders the fixture holds. */
const CHAINS = 10;
/** How many folders deep each chain goes. */
const DEPTH = 900;
/** How many Rust files the `vendor` folder of each chain holds. */
const RUST_FILES_PER_CHAIN = 330;
/** How many Python files the `kept` folder of each chain holds. */
const PYTHON_FILES_PER_CHAIN = 110;
/** The length of one file name; the whole path of a file stays under the system's path limit. */
const FILE_NAME_LENGTH = 180;

/**
 The folder name of one level: two characters, base 36, one name per level, so 900 levels stay two characters wide
 and the deepest path stays under the system's path limit.
 */
const folderNameAt = (level) => {
  return level.toString(36,).padStart(2, '0',);
};

/**
 One file's name: a running number, padding to the fixed length, and the extension the tool recognizes.
 */
const fileNameAt = (index, extension) => {
  const stem = `file${index.toString(36,).padStart(4, '0',)}`;
  const padding = 'n'.repeat(FILE_NAME_LENGTH - stem.length - extension.length - 1,);
  return `${stem}-${padding}.${extension}`;
};

/**
 One file's text: a comment line and a code line, so `tokei` and `cloc` count a code line and a comment line. The
 chain's number is in the text as well as in the name, because `cloc` counts files with identical bytes once.
 */
const fileContent = (chain, index, comment) => {
  return `${comment} file ${chain}-${index}\nconst value${index} = ${index};\n`;
};

const targetDirectory = process.argv[2];
if (targetDirectory === undefined) {
  console.error('usage: node make_the_deep_forest_fixture.ts <folder to create>');
  process.exit(2);
}
mkdirSync(targetDirectory, { recursive: true, },);
// The deepest path is over 2,700 characters, and every step below is written from where the process stands: the
// process walks into each folder it makes, one component at a time, and walks back up at the end of the chain.
process.chdir(targetDirectory,);
let folders = 0;
let rustFiles = 0;
let pythonFiles = 0;
for (let chain = 0; chain < CHAINS; chain += 1) {
  const chainName = `c${chain.toString(36,)}`;
  mkdirSync(chainName,);
  process.chdir(chainName,);
  folders += 1;
  for (let level = 0; level < DEPTH; level += 1) {
    const levelName = folderNameAt(level,);
    mkdirSync(levelName,);
    process.chdir(levelName,);
    folders += 1;
  }
  for (const [folder, extension, count] of [['vendor', 'rs', RUST_FILES_PER_CHAIN], ['kept', 'py', PYTHON_FILES_PER_CHAIN]]) {
    mkdirSync(folder,);
    process.chdir(folder,);
    folders += 1;
    for (let index = 0; index < count; index += 1) {
      writeFileSync(fileNameAt(index, extension,), fileContent(chain, index, extension === 'rs' ? '//' : '#',),);
      if (extension === 'rs') {
        rustFiles += 1;
      } else {
        pythonFiles += 1;
      }
    }
    process.chdir('..',);
  }
  for (let level = 0; level <= DEPTH; level += 1) {
    process.chdir('..',);
  }
}
process.chdir(resolve(targetDirectory,),);
console.log(JSON.stringify({
  targetDirectory: resolve(targetDirectory,),
  chains: CHAINS,
  depth: DEPTH,
  folders,
  rustFiles,
  pythonFiles,
  deepestFilePathLength: 1 + 2 + DEPTH * 3 + '/vendor'.length + 1 + FILE_NAME_LENGTH,
},),);

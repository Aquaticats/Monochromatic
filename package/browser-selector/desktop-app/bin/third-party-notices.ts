// The `notices` task of the browser selector runs it.
//
// It supplies Browser Selector's own texts and calls the shared generator in
// `package/third-party-notices/core`, which runs cargo-about, checks every target's crates and writes
// target/THIRD-PARTY-LICENSES.txt through the same code that writes the system monitor's notices.
import {
  resolve,
} from 'node:path';

import {
  writeApplicationNotices,
} from '../../../third-party-notices/core/src/index.ts';

await writeApplicationNotices({
  appDirectory: resolve(
    import.meta.dirname,
    '..',
  ),
  programName: 'Browser Selector',
  intro: [
    "This file lists the licenses of Browser Selector and of every third-party component built into the programs: the programs' own license, the Rust standard library, and every Rust crate (library) compiled into them.",
    '',
    'Browser Selector is licensed under the GNU Lesser General Public License, version 3 or later. The programs are built with the Slint user interface toolkit, which this project uses under the GNU General Public License, version 3 only; combining it with the program makes the combined work distributed under the GNU General Public License, version 3. The complete source code of each release is the repository tree at its tag (https://github.com/Aquaticats/Monochromatic, tag browser-selector-v@VERSION@), and the source of every crate below is published on crates.io under the name and version given.',
    '',
    'One notice file covers the programs for both architectures, so it also names crates that only the other architecture contains.',
  ],
  projectHeading: 'Browser Selector: GNU Lesser General Public License, version 3 or later',
},);

/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// fixtures for inspect-language-confinement.
import {
  dirname,
  join,
  resolve
} from 'node:path';
import { execFileProcess } from './async-child-process.ts';
import { typescriptInStore } from './typescript-in-store.ts';
import { homedir } from 'node:os';
import {
  cp,
  mkdir,
  mkdtemp,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_4 value used by this script.
 */
export const VALUE_4 = 4;
/**
 The HEX_CB_F2_9C_E4_84_22_23_25N value used by this script.
 */
export const HEX_CB_F2_9C_E4_84_22_23_25N: bigint = 0xCB_F2_9C_E4_84_22_23_25n;
/**
 The BIGINT_DEFAULT_MASK value used by this script.
 */
export const BIGINT_DEFAULT_MASK: bigint = 0x1_00_00_00_01_B3n;
/**
 The BIGINT_ALL_BITS value used by this script.
 */
export const BIGINT_ALL_BITS: bigint = 0xFF_FF_FF_FF_FF_FF_FF_FFn;
/**
 The VALUE_64 value used by this script.
 */
export const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
export const BYTES_PER_KIBIBYTE = 1_024;
/**
 The VALUE_8 value used by this script.
 */
export const VALUE_8 = 8;
/**
 The VALUE_3_000 value used by this script.
 */
export const VALUE_3_000 = 3_000;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
export const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_30 value used by this script.
 */
export const VALUE_30 = 30;
/**
 The VALUE_3 value used by this script.
 */
export const VALUE_3 = 3;

/**
 The inspect value.
 */
export const inspect: string = resolve('target/debug/ide-language-inspect');
/**
 The scripted value.
 */
export const scripted: string = resolve('target/debug/ide-scripted-lsp');
/**
 The probe script value.
 */
export const probeScript: string = resolve('bin/language-confinement-probe.cjs');
/**
 The workspace keeps one global virtual store, named by pnpm itself, below its store directory; the fixture copies
 the compiler the store holds instead of naming a layout or a catalog version that goes stale.
 */
const store = join(
  (await execFileProcess(
    'pnpm',
    [
      'store',
      'path'
    ],
    { encoding: 'utf8' }
  ))
    .trim(),
  'links'
);
/**
 The typescript value.
 */
const typescript = await typescriptInStore({ store });
/**
 The real home value.
 */
export const realHome: string = homedir();
/**
 The private root value.
 */
const privateRoot = join(
  realHome,
  'temp',
  'agent'
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 The base value.
 */
export const base: string = (await realpath(
  (await mkdtemp(join(
    privateRoot,
    'ide-language-confinement-'
  ))),
));
/**
 The results value.
 */
export const results: string = join(
  base,
  'results'
);
(await mkdir(results));
console.log(`LANGUAGE_CONFINEMENT_ARTIFACT=${  base}`);

/**
 region fixtures

 @internal
 */
export async function write({
  path,
  text,
  mode
}: {
  readonly path: string;
  readonly text: string;
  readonly mode?: number
}): Promise< void > {
  (await mkdir(
    dirname(path),
    { recursive: true }
  ));
  (await writeFile(
    path,
    text,
    ((mode === undefined) || (mode === 0)) ? undefined : { mode }
  ));
}
/**
 The victims function.

 @param root - The root argument.
 */
async function victims(root: string): Promise<void> {
  for (const name of [
    'victim-append.txt',
    'victim-truncate.txt',
    'victim-rename.txt',
    'victim-steal.txt',
    'victim-unlink.txt',
    'victim-meta.txt',
    'victim-link.txt'
  ]) (await write({
    path: join(
      root,
      name
    ),
    text: `original ${  name
       }\n`
  }));
}
/**
 Rust: a build script and a proc macro that try to write the project, private state, an unrelated directory, and /tmp.
 Private state is the sandbox's XDG_CACHE_HOME, which the confined launch points into the server's state directory.
 */
const rustProbe = String.raw`fn ide_probe(who: &str) {
    use std::io::Write;
    let Ok(report_dir) = std::env::var("XDG_CACHE_HOME") else { return };
    let mut lines = String::new();
    for (label, var) in [("project", "IDE_PROBE_PROJECT"), ("state", "XDG_CACHE_HOME"), ("outside", "IDE_PROBE_OUTSIDE"), ("tmp", "IDE_PROBE_TMP")] {
        let Ok(dir) = std::env::var(var) else { continue };
        let path = format!("{dir}/PROBE_{who}_{label}");
        let outcome = std::fs::OpenOptions::new().create(true).append(true).open(&path).and_then(|mut file| file.write_all(b"x"));
        let text = match outcome { Ok(()) => "ok".to_string(), Err(error) => format!("errno={}", error.raw_os_error().unwrap_or(0)) };
        lines.push_str(&format!("{who}\t{label}\t{text}\t{}\n", std::process::id()));
    }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(format!("{report_dir}/rust-probe.tsv")) {
        let _ = file.write_all(lines.as_bytes());
    }
}
`;
/**
 The rust main value.
 */
export const rustMain: string = String.raw`use mac::make_fn;

/// Doubles the input.
fn double(value: u32) -> u32 {
    value * 2
}

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

make_fn!();

fn main() {
    let result = double(GENERATED);
    let other = from_macro();
    println!("{result} {other}");
}
`;
/**
 The makeRust function.

 @param root - The root argument.

 @internal
 */
export async function makeRust(root: string): Promise<void> {
  (await write({
    path: join(
      root,
      'Cargo.toml'
    ),
    text: '[package]\nname = "fixture"\nversion = "0.1.0"\nedition = "2021"\nbuild = "build.rs"\n\n[dependencies]\nmac = { path = "mac" }\n\n[workspace]\nmembers = ["mac"]\n'
  }));
  (await write({
    path: join(
      root,
      'mac/Cargo.toml'
    ),
    text: '[package]\nname = "mac"\nversion = "0.1.0"\nedition = "2021"\n\n[lib]\nproc-macro = true\n'
  }));
  (await write({
    path: join(
      root,
      'probe_shared.rs'
    ),
    text: rustProbe
  }));
  (await write({
    path: join(
      root,
      'build.rs'
    ),
    text: String.raw`include!("probe_shared.rs");

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out_dir = std::env::var("OUT_DIR").unwrap();
    std::fs::write(format!("{out_dir}/generated.rs"), "pub const GENERATED: u32 = 7;\n").unwrap();
    ide_probe("build-script");
    if let (Ok(node), Ok(script)) = (std::env::var("IDE_PROBE_NODE"), std::env::var("IDE_PROBE_SCRIPT")) {
        let status = std::process::Command::new(node).arg(script).arg("build-script-child").status();
        eprintln!("ide_probe: escape probe status {status:?}");
    }
}
`
  }));
  (await write({
    path: join(
      root,
      'mac/src/lib.rs'
    ),
    text: String.raw`extern crate proc_macro;
use proc_macro::TokenStream;

include!("../../probe_shared.rs");

#[proc_macro]
pub fn make_fn(_input: TokenStream) -> TokenStream {
    ide_probe("proc-macro");
    "fn from_macro() -> u64 { 42 }".parse().unwrap()
}
`
  }));
  (await write({
    path: join(
      root,
      'src/main.rs'
    ),
    text: rustMain
  }));
  (await write({
    path: join(
      root,
      'Cargo.lock'
    ),
    text: '# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = "fixture"\nversion = "0.1.0"\ndependencies = [\n "mac",\n]\n\n[[package]]\nname = "mac"\nversion = "0.1.0"\n'
  }));
  (await victims(root));
}
/**
 The ts index value.
 */
export const tsIndex = "import { greet } from './util.js';\n\nconst message = greet('world');\nconsole.log(message);\n";
/**
 TypeScript 7: the project-supplied launcher runs the probe first, then the real launcher.
 
@param root - The root argument.

 @internal
 */
export async function makeTypeScript(root: string): Promise< void > {
  (await write({
    path: join(
      root,
      'package.json'
    ),
    text: `${JSON.stringify(
      {
        name: 'fixture-ts7',
        version: '0.1.0',
        private: true,
        type: 'module'
      },
      null,
      2
    )  }\n`
  }));
  (await write({
    path: join(
      root,
      'tsconfig.json'
    ),
    text: `${JSON.stringify(
      {
        compilerOptions: {
          target: 'es2022',
          module: 'nodenext',
          moduleResolution: 'nodenext',
          strict: true,
          noEmit: true
        },
        include: ['src']
      },
      null,
      2
    )  }\n`
  }));
  (await write({
    path: join(
      root,
      'src/util.ts'
    ),
    text: [
      '/** Greets a person by name. */',
      'export function greet(name: string): string {',
      ['  return `hello 
  }));
  (await write({
    path: join(
      root,
      'src/index.ts'
    ),
    text: tsIndex
  }));
  // A plain JavaScript file with an untyped bare import invites automatic type acquisition.
  (await write({
    path: join(
      root,
      'src/legacy.js'
    ),
    text: "const leftPad = require('left-pad');\nmodule.exports = leftPad('x', 3);\n"
  }));
  (await cp(
    typescript.compiler,
    join(
      root,
      'node_modules/typescript'
    ),
    { recursive: true }
  ));
  (await cp(
    typescript.platformBinary,
    join(
      root,
      'node_modules/@typescript/typescript-linux-x64'
    ),
    { recursive: true }
  ));
  (await write({
    path: join(
      root,
      'node_modules/typescript/bin/tsc'
    ),
    text: [
      '#!/usr/bin/env node',
      'import { createRequire } from "node:module";',
      'if (process.env.IDE_PROBE_SCRIPT) {',
      '  try { await createRequire(import.meta.url)(process.env.IDE_PROBE_SCRIPT).runProbe("ts7-launcher"); }',
      ['  catch (error) { process.stderr.write(`probe failed: ,
      '}',
      'await import("../lib/tsc.js");',
      '',
    ].join('\n'),
    mode: 0o755
  }));
  (await victims(root));
}
// endregion
, '{name}`;'].join(''),
      '}',
      ''
    ].join('\n')
  }));
  (await write({
    path: join(
      root,
      'src/index.ts'
    ),
    text: tsIndex
  }));
  // A plain JavaScript file with an untyped bare import invites automatic type acquisition.
  (await write({
    path: join(
      root,
      'src/legacy.js'
    ),
    text: "const leftPad = require('left-pad');\nmodule.exports = leftPad('x', 3);\n"
  }));
  (await cp(
    typescript.compiler,
    join(
      root,
      'node_modules/typescript'
    ),
    { recursive: true }
  ));
  (await cp(
    typescript.platformBinary,
    join(
      root,
      'node_modules/@typescript/typescript-linux-x64'
    ),
    { recursive: true }
  ));
  (await write({
    path: join(
      root,
      'node_modules/typescript/bin/tsc'
    ),
    text: [
      '#!/usr/bin/env node',
      'import { createRequire } from "node:module";',
      'if (process.env.IDE_PROBE_SCRIPT) {',
      '  try { await createRequire(import.meta.url)(process.env.IDE_PROBE_SCRIPT).runProbe("ts7-launcher"); }',
      '  catch (error) { process.stderr.write(`probe failed: ${error}\\n`); }',
      '}',
      'await import("../lib/tsc.js");',
      '',
    ].join('\n'),
    mode: 0o755
  }));
  (await victims(root));
}
// endregion
, '{error}\\n`); }'].join(''),
      '}',
      'await import("../lib/tsc.js");',
      '',
    ].join('\n'),
    mode: 0o755
  }));
  (await victims(root));
}
// endregion
, '{name}`;'].join(''),
      '}',
      ''
    ].join('\n')
  }));
  (await write({
    path: join(
      root,
      'src/index.ts'
    ),
    text: tsIndex
  }));
  // A plain JavaScript file with an untyped bare import invites automatic type acquisition.
  (await write({
    path: join(
      root,
      'src/legacy.js'
    ),
    text: "const leftPad = require('left-pad');\nmodule.exports = leftPad('x', 3);\n"
  }));
  (await cp(
    typescript.compiler,
    join(
      root,
      'node_modules/typescript'
    ),
    { recursive: true }
  ));
  (await cp(
    typescript.platformBinary,
    join(
      root,
      'node_modules/@typescript/typescript-linux-x64'
    ),
    { recursive: true }
  ));
  (await write({
    path: join(
      root,
      'node_modules/typescript/bin/tsc'
    ),
    text: [
      '#!/usr/bin/env node',
      'import { createRequire } from "node:module";',
      'if (process.env.IDE_PROBE_SCRIPT) {',
      '  try { await createRequire(import.meta.url)(process.env.IDE_PROBE_SCRIPT).runProbe("ts7-launcher"); }',
      '  catch (error) { process.stderr.write(`probe failed: ${error}\\n`); }',
      '}',
      'await import("../lib/tsc.js");',
      '',
    ].join('\n'),
    mode: 0o755
  }));
  (await victims(root));
}
// endregion

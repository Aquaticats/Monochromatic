/**
 Package tasks for `@monochromatic-dev/forbidden-strings-cli`, replacing the
 `mise.toml` tasks CI ran through `mise run` with node-native definitions for
 `@monochromatic-dev/monorepo-task-cli`.
 */

import type {
  PackageTaskFile,
  TaskFunctionContext,
} from '../../monorepo-task/cli/src/types.ts';

const tasks: PackageTaskFile = {
  'verify:evidence': {
    description: 'Reconcile retained source manifests with current compiled inputs without hiding mismatches',
    run: 'node bin/verify-evidence.ts',
  },
  'verify:markdown': {
    description: 'Render scanner READMEs and native-verification evidence through the installed CommonMark HTML-tree pipeline',
    run: 'node bin/render-docs.ts',
  },
  'test:scripts': {
    description: "Check the scanner's TypeScript helpers and task bodies with node:test",
    run: 'node --test bin/port-betterleaks-parse.test.ts bin/task-scan-all.test.ts bin/rust-test-output.test.ts bin/guard-verdict.test.ts bin/evidence-root.test.ts bin/source-inventory.test.ts bin/snapshot-host-tools.test.ts',
  },
  'dependencies:fetch': {
    description: 'Fetch the existing locked dependency archives before offline container verification',
    run: 'cargo fetch --locked',
  },
  'lint:clippy:container': {
    description: 'Run all-target/all-feature Clippy with warnings denied in the bounded offline scanner snapshot',
    run: [
      'cargo-shadow lean records target/verification',
      'node bin/test-container.ts --clippy',
    ],
  },
  'test:release:container': {
    description: 'Verify the actual release scanner and all-feature embedding consumers inside the bounded snapshot',
    run: [
      'cargo-shadow lean records target/verification',
      'node bin/test-container.ts --release',
    ],
  },
  'test:guards:observe:container': {
    description: 'Verify exact failure causes, per-operation hook ownership, independent worker cases, and real parallel CLI faults',
    run: [
      'cargo-shadow lean records target/verification',
      'node bin/observe-guards-container.ts',
    ],
  },
  'test:guards:container': {
    description: 'Prove real executable and public-loader panic guards with passing and disabled disposable variants',
    run: [
      'cargo-shadow lean records target/verification',
      'node bin/guard-container.ts',
    ],
  },
  'test:mutation:startup:container': {
    description: 'Re-test startup filter mutations with the full all-feature baseline and complete retained outcomes',
    run: [
      'cargo-shadow lean records target/verification',
      'node bin/mutate-container.ts --startup',
    ],
  },
  'test:mutation:pathname:container': {
    description: 'Mutate only pathname normalization, prefix counting and component masking with the full all-feature baseline and complete retained outcomes',
    run: [
      'cargo-shadow lean records target/verification',
      'node bin/mutate-container.ts --pathname',
    ],
  },
  'test:mutation:container': {
    description: 'Mutation-test embedding owners in a bounded mount-free snapshot, retaining every outcome',
    run: [
      'cargo-shadow lean records target/verification',
      'node bin/mutate-container.ts',
    ],
  },
  'test:container': {
    description: 'Run binary and embedded scanner tests unprivileged with Git 2.56.0 in a bounded mount-free container',
    run: [
      'cargo-shadow lean records target/verification',
      'node bin/test-container.ts',
    ],
  },
  'build': {
    description: 'Build the forbidden-strings binary in release mode',
    run: 'cargo build --release',
  },
  'build:debug': {
    description: 'Build the forbidden-strings binary in debug mode',
    run: 'cargo build',
  },
  'generate:rules': {
    description: 'Regenerate the embedded data/builtin-rules.txt baseline from the vendored betterleaks config',
    run: [
      'node bin/port-betterleaks.ts',
      'cargo run --release --manifest-path ../../forbidden-strings/core.bench/Cargo.toml --bin dialectport',
    ],
  },
  'lint': {
    description: 'Check the scanner without building it, then type-check its TypeScript and lint src and bin',
    run: [
      'cargo check',
      async function runScriptLints({ runChildren, }: TaskFunctionContext): Promise<void> {
        await runChildren('lint:scripts',);
      },
    ],
  },
  'lint:types': { extends: 'lint:types', },
  'lint:scripts:types': { extends: 'lint:types', },
  // mise.toml defaults the same task to both source roots, so `lint` enforces the
  // bans on every package TypeScript file; an explicit path still narrows a one-off run.
  'lint:scripts:oxlint': {
    description: 'Lint the scanner TypeScript in src and bin with Oxlint',
    usage: 'arg "[paths]" var=#true help="Package-relative files or directories to lint (default: src and bin)"',
    run: {
      shell: 'node --input-type=module-typescript -e',
      run: `
const files = parseUsageArgs(process.env.usage_paths ?? '')
const paths = files.length > 0 ? files : ['src', 'bin']
ensureOxlintConfig()
runWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', paths)
`,
    },
  },
  'lint:fuzzing': {
    description: 'Check the fuzzing feature set',
    run: 'cargo check --features fuzzing',
  },
  'lint:clippy': {
    description: 'Clippy with warnings denied in release mode',
    run: 'cargo clippy --release --all-targets -- --deny warnings',
  },
  'lint:clippy:windows': {
    description: 'Clippy for the Windows GNU target with warnings denied',
    run: 'cargo clippy --locked --all-targets --all-features --target x86_64-pc-windows-gnu -- --deny warnings',
  },
  'format:clippy': {
    description: 'Apply Clippy fixes',
    run: 'cargo clippy --fix --allow-dirty --allow-staged',
  },
  'package': {
    description: 'Package the crate for publication',
    run: 'cargo package',
  },
  'publish': {
    description: 'Publish the crate',
    run: 'cargo publish',
  },
  'test': {
    description: 'Run the scanner test suite in release mode',
    run: 'cargo nextest run --release',
  },
  'scan:all': {
    description: 'Scan the complete repository with the release forbidden-strings binary',
    depends: ['build',],
    run: {
      shell: 'node --input-type=module-typescript -e',
      run: `
if (process.env.usage_args !== undefined) { throw new Error('scan:all takes no arguments; remove the words after --') }
// No --rules flag: the root mise [env] exports FORBIDDEN_STRINGS_RULES pointing at the two
// appendixes. --builtin-rules mirrors how the commit gate and CI invoke the scanner.
execFileSync(join(REPO_ROOT, 'package', 'forbidden-strings', 'cli', 'target', 'release', 'forbidden-strings'), ['--builtin-rules', '--all'], { cwd: REPO_ROOT, stdio: 'inherit' })
`,
    },
  },
  'lock:members': {
    description: 'Refresh the workspace lockfile offline',
    run: 'cargo update --offline --workspace',
  },
};

export default tasks;

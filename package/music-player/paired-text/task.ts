/**
 * Typed entry points for the shared text engine. Keep the native tasks in sync with mise.toml.
 */
import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': {
    description: 'Build the shared two-column text library',
    run: 'cargo build --locked',
  },
  'test': {
    description: 'Check wrapping, middle cuts, ink bounds and measurement failures',
    run: 'cargo nextest run --locked',
  },
  'lint:clippy': {
    description: 'Lint the paired text library and its tests',
    run: 'cargo clippy --locked --all-targets -- -D warnings',
  },
  'lint:types': {
    description: 'Check the package task definitions',
    run: 'tsc --ignoreConfig --noEmit --strict --module nodenext --target esnext --allowImportingTsExtensions --types node task.ts',
  },
  'buildAndLint:types': {
    extends: 'buildAndLint:types',
  },
  'format': {
    description: 'Format the paired text library',
    run: 'cargo fmt --all',
  },
  'format:adapters': {
    description: 'Format the native adapters and their Slint window checks',
    run: 'rustfmt --edition 2024 ../android-app/rust/src/heading_jni.rs ../desktop-app/src/ui_deck_heading.rs ../desktop-app/src/ui_deck_heading_render_tests.rs',
  },
} satisfies PackageTaskFile;

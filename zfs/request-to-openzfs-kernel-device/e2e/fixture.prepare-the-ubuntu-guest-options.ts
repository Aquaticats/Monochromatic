// The option types the Ubuntu guest recipe takes, re-exported for its fixture check.
//
// The source modules are the guest recipe itself, not a package artifact a test should reach: this crate ships only
// Rust and has no JavaScript build to import. The test-import rule's documented out-of-scope form is `export ... from`
// (doc/planning/oxlint-test-import-eventual-artifact.md), and this module's own name matches its fixture glob so the
// fixture may import the types back from here.

export type {
  UbuntuGuestBuildOptions,
} from './prepare-the-ubuntu-guest-build.ts';
export type {
  UbuntuGuestInstallOptions,
} from './prepare-the-ubuntu-guest-install.ts';

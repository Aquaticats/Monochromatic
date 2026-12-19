/**
 CI build tasks for @monochromatic-dev/fs-id-core.

 Mirrors the build tasks in this package's mise.toml for the current pnpr publisher.
 The repository's task-system replacement remains a separate proposal.
 */
export default {
  "build": {
    "extends": "build"
  },
  "build:js": {
    "extends": "build:js"
  },
  "build:js:node": {
    "extends": "build:js:node"
  },
  "build:native": {
    "description": "Build the Rust library this package opens, for this operating system and processor",
    "run": "node bin/build-rust-library.ts"
  }
} as const;

/**
 CI build tasks for @monochromatic-dev/monorepo-task-core-exec.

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
  "watch:build": {
    "extends": "watch:build"
  },
  "watch:build:js": {
    "extends": "watch:build:js"
  },
  "lint": {
    "extends": "lint"
  },
  "buildAndLint:types": {
    "extends": "buildAndLint:types"
  },
  "test": {
    "description": "Build the release scanner the CI scan cases drive, then run this package's unit files",
    "depends": [
      "//package/forbidden-strings/cli:build",
      "test:unit"
    ]
  },
  "buildAndTest": {
    "description": "Build the seven node entries, then run unit tests against the built testing seam",
    "depends": [
      "build",
      "test:unit"
    ]
  },
  "test:tsrs-filter": {
    "description": "Run the real-tsrs CLI integration tests (spawns real tsrs; flaky under parallel load, hence .expensive.)",
    "depends": ["build"],
    "run": "node src/tsrs-filter.expensive.unit.test.ts"
  }
} as const;

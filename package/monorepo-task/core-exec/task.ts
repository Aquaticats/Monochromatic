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
  "test:tsrs-filter": {
    "description": "Run the real-tsrs CLI integration tests (spawns real tsrs; flaky under parallel load, hence .expensive.)",
    "depends": ["build"],
    "run": "node src/tsrs-filter.expensive.unit.test.ts"
  }
} as const;

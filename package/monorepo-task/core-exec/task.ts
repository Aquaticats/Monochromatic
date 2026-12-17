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
  "test:tsc-filter": {
    "description": "Run the real-tsc CLI integration tests (spawns real tsc; flaky under parallel load, hence .expensive.)",
    "depends": ["build"],
    "run": "node src/tsc-filter.expensive.unit.test.ts"
  }
} as const;

/**
 CI build tasks for @monochromatic-dev/fuzz-coverage-gate.

 Mirrors the build tasks in this package's mise.toml. GitHub's runners have no mise, and `task-run` builds there only a
 package that has this file, so without it no check of a fuzzing sidecar could build the gate it calls.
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
  }
} as const;

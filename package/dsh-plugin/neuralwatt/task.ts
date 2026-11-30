/**
 CI build tasks for @monochromatic-dev/dsh-plugin-neuralwatt.

 Mirrors the build tasks in this package's mise.toml for the current pnpr publisher.
 The repository's task-system replacement remains a separate proposal.

 This package re-exports the shared NeuralWatt listing recording, which is
 generated at build and Git ignores, so the bundling task names that package's
 generator in its `depends`, and the type check names its cheap check task,
 which fails with one line naming the task to run.
 */
export default {
  "build": {
    "extends": "build"
  },
  "build:js": {
    "extends": "build:js"
  },
  "build:js:node": {
    "extends": "build:js:node",
    "depends": [
      "//package/agent-harness-shared/neuralwatt-listing:generate:listing-recording"
    ]
  },
  "lint:types": {
    "extends": "lint:types",
    "depends": [
      "//package/agent-harness-shared/neuralwatt-listing:check:listing-recording"
    ]
  }
} as const;

/**
 CI build and test tasks for @monochromatic-dev/test-harness-core-expect.

 Mirrors the build and test tasks in this package's mise.toml for the current pnpr publisher.
 The repository's task-system replacement remains a separate proposal.
 */
export default {
  "build": {
    "extends": "build"
  },
  "build:js": {
    "extends": "build:js"
  },
  "build:js:browser": {
    "extends": "build:js:browser"
  },
  "test:unit": {
    "extends": "test:unit"
  },
  "buildAndTest": {
    "description": "Build the neutral artifact, then exercise its unit tests",
    "depends": [
      "build",
      "test:unit"
    ]
  }
} as const;

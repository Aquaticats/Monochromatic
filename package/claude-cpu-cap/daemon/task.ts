/**
 CI tasks for @monochromatic-dev/claude-cpu-cap-daemon.

 Mirrors the build, lint and test tasks in this package's mise.toml, which the checks on GitHub start without Mise.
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
  "lint": {
    "extends": "lint"
  },
  "lint:types": {
    "extends": "lint:types"
  },
  "lint:oxlint": {
    "extends": "lint:oxlint"
  },
  "test:unit": {
    "extends": "test:unit"
  }
} as const;

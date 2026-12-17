/**
 CI build tasks for @monochromatic-dev/pi-plugin-bash-poke.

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
  "test:tui": {
    "description": "Run the fake-terminal TUI verification (needs tmux, failing with an install hint when it is missing; spawns a nested Pi and skips inside a Pi session unless BASH_POKE_TUI_VERIFY=1)",
    "depends": ["build"],
    "run": "node src/tui.expensive.unit.test.ts"
  }
} as const;

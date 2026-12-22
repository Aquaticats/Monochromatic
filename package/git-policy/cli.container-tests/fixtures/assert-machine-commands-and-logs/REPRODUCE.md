# Reproduce the comparison

Run the two TypeScript test files with a scratch home and an inert search path:

```sh
# package/git-policy/cli/bin: the TypeScript assertions this fixture freezes
env -i HOME=<scratch-home> PATH=/usr/bin:/bin LANG=C.UTF-8 \
  node package/git-policy/cli/bin/native-rented-machine-command.unit.test.ts
env -i HOME=<scratch-home> PATH=/usr/bin:/bin LANG=C.UTF-8 \
  node package/git-policy/cli/bin/native-rented-machine-log-names.unit.test.ts
```

Run the Rust controls from the sidecar package:

```sh
# package/git-policy/cli.container-tests: focused suite
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- \
  --test assert_machine_commands_and_logs --no-fail-fast
```

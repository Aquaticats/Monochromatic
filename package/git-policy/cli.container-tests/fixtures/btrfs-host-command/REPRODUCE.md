# Reproducing the btrfs host command reference corpus

The corpus was captured from the live TypeScript before the Rust port.
The source revision is `879c2d54de180254dbb6ec76b9501a296f7b9bf3`.
The disposable capture generator ran the TypeScript wrapper twice over inert
stand-in programs and compared both output folders with `diff -r`.
The generator is not committed.

Run the Rust replay of the committed corpus with:

```sh
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- --test btrfs_host_command_reference_corpus --test btrfs_host_command_filter_tests --test btrfs_host_command_cli_tests --test btrfs_host_command_cleanup_tests
```

The replay uses the crate's native stand-in program and disposable case folders.
It executes no real Btrfs operation,
mount,
privileged action,
guest,
service or hardware.

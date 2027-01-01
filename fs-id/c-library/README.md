# monochromatic-fs-id-c-library

Lets a program in another language use [`monochromatic-fs-id`](../core-rust/README.md) by opening a shared library:
`.so`,
`.dylib` or `.dll`.

`@monochromatic-dev/fs-id-core` is the one user today.

## The functions

```c
// as C would declare them
void *fs_id_start(const char *path, uint8_t preserve_target_path);
char *fs_id_take(void *ticket);
void fs_id_free_text(char *text);
uint8_t fs_id_is_valid(const char *text);
```

`fs_id_start` leaves the work to a thread and returns a ticket at once.
Call `fs_id_take` with the ticket now and then.
It returns null while the work runs,
and then the answer.
With the answer the ticket is used up.
Give the answer back to `fs_id_free_text` when you have read it.

Every text is UTF-8 and ends with a zero byte.

## The answer

The first line says what happened:

```text
stable
fs-uuid
fs-uuid_1bb3d23e-...
```

```text
runtime
device-number
device-number_82
no fs-uuid: findmnt printed no UUID for this filesystem
```

```text
unsupported
freebsd
```

```text
failed
cannot read the path /missing: No such file or directory (os error 2)
```

The reason after `runtime` and the message after `failed` run to the end and may hold line breaks.

## Speed test

`src/speed_tests.rs` times one whole answer from `fs_id_start` to the text `fs_id_take` gives,
on a made-up file under its own target folder,
with a throwaway home and a stand-in `findmnt` first on its search path.
An answer is what a program in another language waits for,
so its processor time (this process and its waited-for children) is compared in turns against `/usr/bin/true`.
The bound is 2.31 times `true`,
one and a half times the highest of five measured ratios (1.485 to 1.534) on 2026-12-25
on a rented Google Cloud machine (4 vCPUs,
c3-standard-4,
16 GiB,
Intel Xeon Platinum 8481C CPU @ 2.70 GHz);
the control against itself ranged 1.003 to 1.017 and is allowed 1.25.

## Checks

```text
pants --no-pantsd export-codegen //package/fs-id/c-library:lint.types
pants --no-pantsd export-codegen //package/fs-id/c-library:test
```

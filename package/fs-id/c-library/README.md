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

## Checks

```text
pants --no-pantsd export-codegen //package/fs-id/c-library:lint.types
pants --no-pantsd export-codegen //package/fs-id/c-library:test
```

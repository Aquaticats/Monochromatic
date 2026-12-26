# windows-core 0.101.0 `implement` trips Clippy's `shadow_reuse` on its own interface token

## Symptom

With `-D clippy::shadow-reuse`,
a Windows build fails on any `#[windows::core::implement(...)]` type:

```text
error: `IMMNotificationClient` is shadowed
    --> src\output_cpal_windows.rs:289:58
     |
 289 | #[windows::core::implement(windows::Win32::Media::Audio::IMMNotificationClient)]
     |                                                          ^^^^^^^^^^^^^^^^^^^^^
     |
note: previous binding is here
    --> src\output_cpal_windows.rs:289:58
```

The previous binding is the same token in the same attribute;
a short trait name and a full path both trigger it.

## Root cause

`windows-implement` 0.101.0 expands to code whose tokens take the span of the interface path in the attribute.
`quote_spanned!` with `interface_chain.implement.span` is at
`windows-implement-0.101.0/src/gen.rs:319-321` and again at `:386-387`,
`:457-458`,
`:496-497`,
`:524-525`.
The generated bindings therefore carry the span of the interface token itself,
and Clippy's span-based shadow check reads one generated binding as shadowing another at that span.
No user code is written at that span;
the macro owns it.

## Verification

- Clippy from `nightly-2026-12-25` with the crate lints (`clippy::shadow-reuse = "deny"`).
- `#[windows::core::implement(IMMNotificationClient)]` fails.
- `#[windows::core::implement(windows::Win32::Media::Audio::IMMNotificationClient)]` fails at the same line.
- Adding `#[allow(clippy::shadow_reuse)]` on the struct clears the error and the build passes.

## Verified workarounds

Put the allow on the annotated type,
not across the module:

```rust
// Clippy reads the implement macro's generated bindings at the span of its interface token
// and reports the same token as shadowed by itself; the macro owns those names.
#[allow(clippy::shadow_reuse)]
#[windows::core::implement(windows::Win32::Media::Audio::IMMNotificationClient)]
struct DefaultChanged {
    // fields
}
```

Tradeoff:
the allow covers the whole type's generated code,
not only the macro expansion;
keep the type small and the comment beside the allow.

## What does not work

- Importing the trait under its short name:
  fails.
- Writing the full path in the attribute:
  fails.
- Removing the trait import:
  the `client: IMMNotificationClient` field types no longer resolve.

## Upstream filing decision

Nothing is filed from this repository.
The defect is in Clippy seeing macro-generated spans as bindings,
so the fix belongs upstream in Clippy or windows-rs.
No prototype was made and no filing was requested.

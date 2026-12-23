# Windows Server 2025: `SetNamedSecurityInfoW` on a folder can undo rights set on a folder inside it at the same moment

## Symptom

A test gave a folder its own protected list of rights with `SetNamedSecurityInfoW` and read it back at once.
Now and then the list was the one inherited from the parent folder,
as if the call had never happened,
although it had returned `ERROR_SUCCESS`.
In `wfwc` this showed as a security test that failed once and passed in the other runs:

```text
thread 'win::acl::tests::ancestor_replacement_rights_are_refused' panicked at src/win/acl_tests.rs:255:9:
delete on an ancestor must be refused
```

The check under test was right:
at that moment the right to delete was not there.

## Root cause

Another thread set the rights of the parent folder at the same time.
Microsoft documents that the call does not stop at the folder it names:
["the system automatically propagates any inheritable access control entries (ACEs) to existing child objects"](https://learn.microsoft.com/en-us/windows/win32/api/aclapi/nf-aclapi-setnamedsecurityinfow#:~:text=the%20system%20automatically%20propagates%20any%20inheritable%20access%20control%20entries).
For that it goes through the folders inside and writes their lists again.
A list that somebody set in between is overwritten with the one worked out from what was there before.
That order of reading and writing is our reading of the measurement;
Windows' source is not open,
and the page does not mention the case.

The parent's rights were set again by nearly every test,
each time to the same value.
Setting the same rights again is enough.

## Verification

Measured on Windows Server 2025,
build 26100.1742,
on 2026-12-23,
as the `SYSTEM` account.
Each round makes 500 folders one after the other inside one parent,
gives each a protected list with a right of its own,
waits 2 ms and reads the list back:

- nobody touches the parent:
  0 of 500 lost their own list,
  and 0 of 500 when repeated.
- four threads set the parent's rights again and again:
  17 of 500 lost it,
  and 4 of 500 when repeated.

The heart of the harness,
with `apply_sddl` and `inspect_dacl` from `package/windows-firewall/service-app/src/win/acl_tests.rs`:

```rust
// scratch test, not kept in the repository
let parent = PathBuf::from(r"C:\wfwc-race-tests");
let inherited = "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;GRGX;;;BU)";
// four threads run this line in a loop:
apply_sddl(&parent, inherited, None);
// meanwhile, 500 times with a new child:
apply_sddl(&child, "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;0x10000;;;BU)", None);
std::thread::sleep(Duration::from_millis(2));
assert!(inspect_dacl(&child)?.ancestor_foreign_replacer);
```

Running only the tests about rights,
60 times with the old test program and 60 times with the mended one,
showed no failure in either:
that comparison cannot tell them apart.

## Verified workarounds

- Set the rights of the shared parent once per process,
  before anything is made inside it
  (`std::sync::Once` in `acl_tests.rs`).
  With nobody setting the parent's rights again,
  1000 of 1000 folders kept theirs.
  It does not help against another process that does so.

## What does not work

- A protected list (`D:P`,
  `PROTECTED_DACL_SECURITY_INFORMATION`) on the folder inside.
  All lists in the measurement were protected.
- Trusting `ERROR_SUCCESS`.
  Code that depends on the rights reads them back when it uses them,
  as `wfwc` does before it believes a folder.

## Upstream filing decision

Nothing is filed.

1. Is it upstream's fault?
   The propagation is documented,
   the lost list is not.
2. Can they fix it?
   Probably,
   but it sits in the library every installer uses.
3. Is the use supported?
   Yes,
   both calls are ordinary.
4. Would they welcome a report?
   There is no public tracker for this part of Windows;
   the page itself takes corrections.
5. Will they likely fix it?
   No sign either way.
6. Prototyped a fix?
   Not possible without the source.

A sentence on the documentation page is all that could be asked for,
and that is not worth the poster's account.

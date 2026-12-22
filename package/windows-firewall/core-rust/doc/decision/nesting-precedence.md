# Nested watches: why wfwc resolves precedence itself

## The use case

Overlapping watches with **conflicting** policies are the motivating case, not an
edge case:

```
wfwc watch add "C:\Program Files"        --direction out --action allow
wfwc watch add "C:\Program Files\Adobe"  --direction out --action block
```

## Why the firewall cannot do this for us

**Windows Firewall has no rule ordering.** Precedence is fixed and not
configurable:

1. explicit block
2. explicit allow
3. the profile default

Suppose wfwc naively emitted both watches' rules for `Adobe\reader.exe` — an
ALLOW from the outer watch and a BLOCK from the inner. The block would win, and
the example above would appear to work.

Now invert it: blocklist a tree, allowlist a subfolder inside it.

```
wfwc watch add "C:\Games"          --direction out --action block
wfwc watch add "C:\Games\Trusted"  --direction out --action allow
```

Emitting both rules **cannot** work. The outer block still beats the inner allow,
so the subfolder exception is unexpressible. There is no firewall-level setting
that fixes it.

The first arrangement working is therefore an accident of which policy happened
to be on the inside. Relying on it would mean shipping something that works in
one direction and silently fails in the other.

## The rule

**Exactly one watch owns each executable, and only that watch's rules are ever
emitted.**

Ownership is resolved in `own.rs` before anything reaches the firewall, so both
nesting directions behave identically.

For each discovered executable, candidate watches are tried **deepest root
first**; the first that *claims* it owns it. A watch claims a file when all hold:

* its root is a prefix of the path (by whole path components — `C:\Games2\a.exe`
  is not inside `C:\Games`), and it is recursive or the file is a direct child;
* the file is within `--max-depth`;
* the extension is in the watch's `--ext` set;
* no `--exclude` glob matches the path relative to the root.

Comparison is case-folded throughout, because Windows paths are case-insensitive.

## Fall-through

Because ownership is "first watch that claims", an `--exclude` on an *inner*
watch hands the file back to the enclosing one:

```
wfwc watch add "C:\Program Files\Adobe" --action block --exclude "Acrobat/**"
```

Acrobat's binaries fall through to Program Files' allow policy. Verified on a
real machine: excluding `deep/**` from an inner block watch moved `c.exe` from a
BLOCK rule back to the outer watch's ALLOW rule, with no doubled rules at any
point.

If no watch claims a file, it gets no rules — and any stale wfwc rule naming it
is removed.

## Consequences

* `reconcile.rs` re-issues a rule when ownership moves between watches, so the
  `w` back-pointer in its description stays truthful. Adding
  `C:\Program Files\Adobe` to an existing `C:\Program Files` watch produces
  *2 removals and 2 additions*, not 2 additions.
* `Plan::apply` orders **removals before additions**. When ownership moves, an
  add-then-remove order would leave a window in which both rules exist — and
  Windows' fixed precedence would apply the block of the pair, which is wrong in
  one of the two directions.
* `wfwc watch sync <one-watch>` still reconciles against the *whole* watch list.
  Ownership is a property of the set; reconciling one watch in isolation would
  hand it files a nested watch owns.
* `wfwc explain <path>` exists because a precedence system nobody can interrogate
  is a precedence system nobody can trust. It names the owning watch and, for
  every watch that contains the path but did not win, why it lost.

## Under default-deny outbound

Once `DefaultOutboundAction` is Block, a *block* watch nested inside an *allow*
watch becomes redundant — the file would be blocked anyway by falling through to
the default. Both spellings still work and wfwc supports both:

```
# explicit — survives the default being flipped back, self-documenting in wf.msc
wfwc watch add "C:\Program Files\Adobe" --direction out --action block

# implicit — Adobe is simply never allowlisted
wfwc watch add "C:\Program Files" --direction out --action allow --exclude "Adobe/**"
```

`wfwc explain` reports when a rule is redundant given the current default, so the
distinction is visible rather than something to work out from first principles.

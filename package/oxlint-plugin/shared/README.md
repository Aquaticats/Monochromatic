# Oxlint shared runtime helpers

Small runtime primitives shared by the Monochromatic oxlint plugin packages.

The package intentionally stays tiny:
it owns the character-class predicates,
the whitespace-delimited token scan,
the TSDoc block-tag list,
the static member name extractor
and untyped-record guards
that multiple shipped plugins need while linting source code.

`staticMemberName` answers the static name of a member expression once:
only a non-computed `Identifier` property names a member statically,
while computed accesses (including string-literal keys) and private identifiers yield `NO_STATIC_MEMBER_NAME`.

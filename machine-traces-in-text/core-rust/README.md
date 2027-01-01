# monochromatic-machine-traces-in-text

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Finds the traces a branch may not publish in one line of text:
addresses,
machine and provider identifiers,
keys,
project and account shapes,
live machine labels,
and lines of a machine listing.

The crate reads only text.
It starts no program,
asks no provider and keeps no state.
`refusing_classes_in_line` names the classes one line holds.
`is_a_listing_line` recognises a row `mvm list` printed,
including the truncated and quoted rows a log or a sentence carries.
`added_lines_in`,
`new_file_names_in` and `commit_message_lines_in` cut a branch's diff,
new file names or commit log into the places a scan prints,
in the format `mvm scan-a-branch` reads from `git`.

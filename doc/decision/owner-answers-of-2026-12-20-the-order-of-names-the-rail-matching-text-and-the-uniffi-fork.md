# Owner answers of 2026-12-20: the order of names, the rail, matching text and the UniFFI fork

The owner answered four questions through the question tool on 2026-12-20;
the answers came back at 16:27 (-05:00).
Each answer is given with the text of the option chosen,
because the answer covers what that text says and nothing more.
The questions followed [the proposal on how both apps order names][proposal],
with the reviews it holds and the sizes of the real builds in its last section,
[the record of what differs in matching text][matching],
and step 5's run of the host tests on the generated Kotlin.
They settle what [the earlier answers][earlier] left open on these points.

## A correction that came first

The question on the order of names began by withdrawing a word.
The session's own earlier option had named "locale-aware order on both apps" as the gain.
No option was locale-aware:
every candidate is Unicode's root order,
which follows no language,
and Android's collator today is the root order as well (`Locale.ROOT`).
An order that follows the system's language was not offered;
it would need all of ICU4X's data and a choice of language,
and nobody has priced it.

## The order of names

The owner chose option A,
"ICU4X root order,
data in the crate (Recommended)".
The option's text:
"How:
the shared crate orders names with ICU4X's collator (icu_collator 2.4.1,
root order,
case and accents ignored);
the root order's data is baked into the crate as 11 generated files.
Adds 0.24 MB to the desktop binary and to each Android library and package.
Pros:
one order on every device and Android release (Android's own collator moves with its ICU,
version 58 to 78 across the releases the app supports);
agrees with ICU on a JVM on every measured pair;
the catalog's trust check admitted it with no exception.
Cons:
the desktop's order changes,
e.g.
"~Name" before "Name",
æ before É,
wide letters and kana grouped with their plain forms:
639 of 5,050 hand-picked hard pairs,
about 1 pair in 170,000 of generated titles.
Making sort keys costs about 2.6 times the desktop's key now (about 0.5 s instead of 0.2 s for a million titles,
measured with all the data);
sorting the 500 tied results about 0.27 ms.
The generated files must be regenerated when ICU4X's data changes,
and keep a workaround that empties data the root order never reads.
Ranks first:
the expected order at the smallest size measured."

## Android's folder rail and folder index

The owner chose option A,
"Move them onto the shared order (Recommended)".
The option's text:
"How:
after step 7,
Android's FolderRail.kt and FolderIndex.kt get their sort key from the shared crate;
railCollator() and AsciiCollation.kt go.
Pros:
one order everywhere on both apps;
less Kotlin to keep.
Cons:
one more round of work after step 7;
the rail and folder index change order the same way Search does;
the cost of asking Rust for keys when the rail is built is not measured.
Ranks first:
the only way to one order across all three."

## Matching text on Android

The owner chose option A,
"The crate's tables on both apps (Recommended)".
The option's text:
"How:
Android drops its Kotlin text normalization and the shared crate normalizes,
as on the desktop (unicode-normalization at Unicode 18,
its own table of combining marks,
Rust's lowercasing).
Pros:
both apps find the same tracks on every Android release;
no new dependency;
desktop results unchanged;
the Kotlin code goes in step 7.
Cons:
Android stops following its platform's Unicode updates until the app is rebuilt;
existing Android results change for characters newer than the phone's tables.
Ranks first."

## The account that holds the UniFFI fork

The owner chose option A,
"Aquaticat (Recommended)".
The option's text:
"Your personal account,
where your other forks live.
Pros:
follows the pattern you already use;
you own it directly.
Cons:
tied to your personal account rather than the project's organization.
Ranks first:
it is where your forks already are."

The question said what follows from the answer:
the fork is made under that account,
one commit adds a `uniffi.toml` setting that names the loader function,
and the catalog's three UniFFI entries are pinned to that commit.
The fork is public.
Nothing goes upstream until the owner has read the pull request's text.

Note 2026-12-27:
The fork option was carried out.
Its one commit,
the `loader_function` setting,
was merged upstream as `2e66b4d8e031` in pull request 3130 on 2026-12-21.
The repository no longer pins the fork.
`rust-catalog.toml` pins these three UniFFI entries:
`uniffi`,
`uniffi-bindgen-kotlin-jni` and `uniffi-bindgen-kotlin-jni-runtime`.
They point at `https://github.com/mozilla/uniffi-rs`.
The revision is `3c41e07ccb2e576b955ef0a3b5db4e652844b51c`.
No release contains the setting yet.

[proposal]: ../planning/music-player-shared-search-tie-order-collator-proposal.md
[matching]: ../planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md
[earlier]: owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md

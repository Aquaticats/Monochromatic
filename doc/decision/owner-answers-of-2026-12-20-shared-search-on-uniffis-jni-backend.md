# Owner answers of 2026-12-20: shared Search on UniFFI's JNI backend

The owner answered five questions on 2026-12-20,
in two sittings of the question tool that both ended at about 09:29 (-05:00),
and a sixth at about 10:08.
The questions came from a review of a plan written outside the repository:
move the desktop's Search index and matcher into a shared crate,
`package/music-player/search-core`,
and have Android call it through UniFFI's JNI backend (`uniffi-bindgen-kotlin-jni`).
The plan arrived as a bundle,
`shared-search-bundle.zip`,
made against `main` at `ab3a93b3`.
Each answer covers only what its option's text said;
the text is quoted under its heading.

## What the plan rests on

The bundle quotes the owner's decision as:
"New plan:
Do UniFFI with JNI now,
sharing search now,
more later.
Any bugs:
We'll fork UniFFI and fix it ourselves."
The session that asked these questions read that sentence in the bundle and did not hear it first-hand.

The plan numbers its steps,
and the questions and answers use those numbers:

1.  Move the desktop's Search into `search-core`.
2.  Add the UniFFI surface to `search-core` behind a feature.
3.  Add the Kotlin generator binary.
4.  Generate the JNI scaffolding in `android-app/rust`.
5.  Generate the Kotlin in the Gradle build.
6.  Add the R8 keep rules.
7.  Switch Android's Search to the shared index.
8.  Verify on the device.
9.  Update the documents.

## How far the work goes

The bundle asked that nothing change until the owner said to start.
The question asked how far to go now,
and offered "Steps 1 to 3 (Recommended)",
"Step 1 only" and "Not yet".
The owner answered in their own words:
"The peak-cache work session is dead.
Do all."
So every step of the plan is to be built,
and no step waits for peak-cache work.

## Where the peak-cache work stands

The plan held steps 4 onward until another agent's peak-cache work in `truepeak-core` had merged,
because both edit `android-app/rust/Cargo.toml` and `android-app/rust/src/lib.rs`.
The owner chose "Already merged to main".
The option's text:
"Steps 4 onward can then follow steps 1 to 3 without waiting."

## How the generated Kotlin loads the native library

The generated Kotlin calls `System.loadLibrary("musicplayer_native")` itself,
while the app's Robolectric tests load a private copy per sandbox through `loadPlayerLibrary()`.
The plan expected the by-name load to break those tests and had not tested it.
The question said the break is confirmed at step 5 before any fix,
and asked which fix follows if it is confirmed.
The owner chose "Fix it in your UniFFI fork (Recommended)".
The option's text:
"How:
one commit on a fork of `mozilla/uniffi-rs` under your account
adds a `uniffi.toml` setting that names the loader function,
also offered upstream;
the catalog's three UniFFI entries become `git` plus `rev` pins until a release has it.
Pros:
generated code is used as generated and your fork rule is followed.
Cons:
the fork exists from the first Android step and must be created."
So the plan's Gradle step that rewrites the generated line is not built.

## The order of tied Search results on Android

Results that tie on everything else are ordered on Android by its ICU collator
(`railCollator()` in `SearchIndexRank.kt`),
and the desktop's code orders them by its own key:
lowercased,
accents dropped,
then code point.
The plan listed the desktop's order on Android as decided.
The owner chose "Research a shared collator first".
The option's text:
"How:
before step 7 I research a Rust collator (ICU4X is the candidate;
I have not yet read what it offers),
measure its size and speed,
and bring you the result.
Pros:
locale-aware order on both apps.
Cons:
changes the desktop's order too,
adds a dependency and delays Android's switch."
So step 7 waits for that result and for the owner's decision on it.
The same question said that matching would use Rust's Unicode tables instead of Android's ICU;
no option decided that,
so it is still open.

## The lint allow on the generated scaffolding

Step 4 includes the generated JNI scaffolding in `android-app/rust` inside a module marked
`#[allow(unsafe_op_in_unsafe_fn, clippy::all, clippy::pedantic, clippy::restriction, clippy::nursery)]`.
The owner chose "Allow on the generated module (Recommended)".
The option's text:
"Pros:
unblocks step 4;
the allow covers one module that holds only `include!`d generated code,
with its reason and a note beside it.
Cons:
lint findings inside generated code go unseen."

## Concurrency locks

At about 10:07 (-05:00) the owner wrote:
"On locks:
Use as few of them as possible,
preferably none."
Two things are called locks in this work,
so the question tool asked which was meant.
The owner chose "Concurrency locks in code (Recommended)".
The option's text:
"Mutexes,
read-write locks and lock files.
What I do:
tell every running code round to add none (one owner per item,
messages between threads,
atomic swaps),
have each name in its report any lock it keeps and why,
and design the shared Search index's Android surface
without the read-write lock and two mutexes the outside prototype used;
that design comes to you before step 2 starts.
The cache's time locks and Opus locks stay as designed."
So step 2 waits for that design and the owner's word on it,
and the plan's sentence that the index sits behind a lock no longer stands.
The instruction also covers the peak-cache rounds of the same day.

## What these answers leave open

- The text of any pull request to `mozilla/uniffi-rs`,
   which the owner sees before it is opened.

The matching text on Android,
the account that holds the fork,
and the order of tied results the owner settled later the same day:
[the answers on the order of names, the rail, matching text and the fork](owner-answers-of-2026-12-20-the-order-of-names-the-rail-matching-text-and-the-uniffi-fork.md).

Each is asked when the step it decides is next,
and until then is kept in [`questions-for-the-owner.md`](../handover/questions-for-the-owner.md).

Note 2026-12-27:
The fork option was carried out.
Its one commit,
the `loader_function` setting,
was merged upstream as `2e66b4d8e031` in pull request 3130 on 2026-12-21.
The repository now pins these three UniFFI entries:
`uniffi`,
`uniffi-bindgen-kotlin-jni` and `uniffi-bindgen-kotlin-jni-runtime`.
They point at `https://github.com/mozilla/uniffi-rs`.
The revision is `3c41e07ccb2e576b955ef0a3b5db4e652844b51c`.
`package/music-player/search-core/uniffi.toml` keeps the same `loader_function` setting.
No release contains the setting yet.

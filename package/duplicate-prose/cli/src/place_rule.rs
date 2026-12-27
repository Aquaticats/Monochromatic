//! What:
//!     Weighs the raw scores and lengths of two places into the single result
//!     that step 6 of "The method for places" compares with the cut-off.
//! Why:
//!     The report shows a pair of places only when that result reaches the cut-off,
//!     and every signal is computed from the stored scores and texts without another request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // placeRule.ts
//! // placeRuleSignals(input: PlaceRuleInput): PlaceRuleSignals
//! // placeRuleResult(input: PlaceRuleInput): number
//! ```

/// Import the ordering type that a score comparison returns.
/// What:
///     `Ordering` has the three values `Less`,
/// `Equal` and `Greater`;
///     its sibling `bool` is the answer of a plain comparison.
/// Why:
///     Sorting statements by score asks a comparison function which one comes first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the negative, zero or positive result of a comparator.
/// ```
use std::cmp::Ordering;
/// Import the set that holds one text's shared-word entries.
/// What:
///     `HashSet` is an unordered collection of unique owned values;
///     its siblings `BTreeSet` keeps sorted order and `Vec` keeps duplicates.
/// Why:
///     The share of common words compares two sets without counting a repeated word twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>().
/// ```
use std::collections::HashSet;

/// What:
///     The first-model directional score from which a place pair goes to step 4,
///     copied from `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     Step 3 of "The method for places" keeps pairs whose higher `rerank-3-lite` score reaches this value,
///     and the number belongs in one named place beside the rule it feeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACE_RULE_FIRST_PASS_LITE_AT_LEAST = 0.62;
/// ```
pub const PLACE_RULE_FIRST_PASS_LITE_AT_LEAST: f64 = 0.62;
/// What:
///     The second-model directional score from which a place pair goes on to step 5,
///     copied from `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     Step 4 of "The method for places" keeps pairs whose higher `rerank-2.5` score reaches this value,
///     and the number belongs in one named place beside the rule it feeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACE_RULE_SECOND_PASS_AT_LEAST = 0.54;
/// ```
pub const PLACE_RULE_SECOND_PASS_AT_LEAST: f64 = 0.54;
/// What:
///     The rule cut-off and the people-facing score that cut-off stands for.
/// Why:
///     Step 6 of "The method for places" shows a pair whose result is -0.25 or more,
///     and a person reads the same pair as the score 1 / (1 + e^-result);
///     keeping both numbers in one setting keeps report and check from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaceRuleShowCutoff = { result: number; peopleScore: number };
/// const PLACE_RULE_SHOW_CUTOFF: PlaceRuleShowCutoff = { result: -0.25, peopleScore: 1 / (1 + Math.exp(0.25)) };
/// ```
pub struct PlaceRuleShowCutoff {
    /// The rule result from which step 6 shows a pair.
    pub result: f64,
    /// The people-facing score that this result stands for.
    pub people_score: f64,
}
/// What:
///     The one named setting holding both the rule result cut-off and the people-facing score it stands for.
/// Why:
///     Report and check compare against the result while people read the score,
///     so both values belong in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACE_RULE_SHOW_CUTOFF: PlaceRuleShowCutoff = { result: -0.25, peopleScore: 0.43782349911420193 };
/// ```
pub const PLACE_RULE_SHOW_CUTOFF: PlaceRuleShowCutoff = PlaceRuleShowCutoff {
    result: -0.25,
    people_score: 0.43782349911420193,
};
/// What:
///     Turns a rule result into the number between 0 and 1 that people see.
/// Why:
///     A person reading a result expects a score between 0 and 1,
///     and the logistic curve keeps its order while mapping every result into that range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function peopleScoreFromResult(result: number): number {
///   return 1 / (1 + Math.exp(-result));
/// }
/// ```
pub fn people_score_from_result(result: f64) -> f64 {
    // `exp(-result)` is e raised to the negative result that the logistic formula divides by.
    return 1.0 / (1.0 + (-result).exp());
}

/// What:
///     The average of the `lite once` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule subtracts this average before dividing by the spread,
///     so the signal is weighed on the same scale as the others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LITE_ONCE_AVERAGE = 0.6954856674893322;
/// ```
pub const LITE_ONCE_AVERAGE: f64 = 0.6954856674893322;
/// What:
///     The spread of the `lite once` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule divides the centred signal by this spread before applying its weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LITE_ONCE_SPREAD = 0.11271256023763415;
/// ```
pub const LITE_ONCE_SPREAD: f64 = 0.11271256023763415;
/// What:
///     The weight of the `lite once` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule multiplies the standardized signal by this weight before adding it to the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LITE_ONCE_WEIGHT = -0.0360967468789586;
/// ```
pub const LITE_ONCE_WEIGHT: f64 = -0.0360967468789586;

/// What:
///     The average of the `rerank-2.5 once` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule centres the averaged second-model score with this average.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECOND_ONCE_AVERAGE = 0.6098580162805991;
/// ```
pub const SECOND_ONCE_AVERAGE: f64 = 0.6098580162805991;
/// What:
///     The spread of the `rerank-2.5 once` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule scales the centred second-model score by this spread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECOND_ONCE_SPREAD = 0.11653848012232557;
/// ```
pub const SECOND_ONCE_SPREAD: f64 = 0.11653848012232557;
/// What:
///     The weight of the `rerank-2.5 once` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule gives the averaged second-model score this largest positive weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECOND_ONCE_WEIGHT = 0.428276738473579;
/// ```
pub const SECOND_ONCE_WEIGHT: f64 = 0.428276738473579;

/// What:
///     The average of the `lite half` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule centres the best-half average of the shorter place with this average.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LITE_HALF_AVERAGE = 0.6227205638691817;
/// ```
pub const LITE_HALF_AVERAGE: f64 = 0.6227205638691817;
/// What:
///     The spread of the `lite half` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule scales the centred best-half average by this spread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LITE_HALF_SPREAD = 0.10815767318892387;
/// ```
pub const LITE_HALF_SPREAD: f64 = 0.10815767318892387;
/// What:
///     The weight of the `lite half` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule adds this weight times the standardized best-half average to the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LITE_HALF_WEIGHT = 0.26529611193914954;
/// ```
pub const LITE_HALF_WEIGHT: f64 = 0.26529611193914954;

/// What:
///     The average of the `lite back half` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule centres the best-part average of the longer place with this average.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LITE_BACK_HALF_AVERAGE = 0.6265001428024186;
/// ```
pub const LITE_BACK_HALF_AVERAGE: f64 = 0.6265001428024186;
/// What:
///     The spread of the `lite back half` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule scales the centred longer-place average by this spread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LITE_BACK_HALF_SPREAD = 0.1082061516164256;
/// ```
pub const LITE_BACK_HALF_SPREAD: f64 = 0.1082061516164256;
/// What:
///     The weight of the `lite back half` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule gives the longer-place average nearly the largest positive weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LITE_BACK_HALF_WEIGHT = 0.4261249752273897;
/// ```
pub const LITE_BACK_HALF_WEIGHT: f64 = 0.4261249752273897;

/// What:
///     The average of the `ratio` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule centres the share of words in the shorter text with this average.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RATIO_AVERAGE = 0.5788647322817168;
/// ```
pub const RATIO_AVERAGE: f64 = 0.5788647322817168;
/// What:
///     The spread of the `ratio` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule scales the centred length ratio by this spread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RATIO_SPREAD = 0.2493632123314032;
/// ```
pub const RATIO_SPREAD: f64 = 0.2493632123314032;
/// What:
///     The weight of the `ratio` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule gives the length ratio its small positive weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RATIO_WEIGHT = 0.0032373734463735015;
/// ```
pub const RATIO_WEIGHT: f64 = 0.0032373734463735015;

/// What:
///     The average of the `size` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule centres the natural logarithm of the shorter word count with this average.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIZE_AVERAGE = 4.806089273434521;
/// ```
pub const SIZE_AVERAGE: f64 = 4.806089273434521;
/// What:
///     The spread of the `size` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule scales the centred shorter-length logarithm by this spread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIZE_SPREAD = 0.6352243709540616;
/// ```
pub const SIZE_SPREAD: f64 = 0.6352243709540616;
/// What:
///     The weight of the `size` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule subtracts the standardized shorter-length logarithm times this weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIZE_WEIGHT = -0.087084810269579;
/// ```
pub const SIZE_WEIGHT: f64 = -0.087084810269579;

/// What:
///     The average of the `sharedWords` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule centres the share of common words with this average.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_WORDS_AVERAGE = 0.18598471767293207;
/// ```
pub const SHARED_WORDS_AVERAGE: f64 = 0.18598471767293207;
/// What:
///     The spread of the `sharedWords` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule scales the centred share of common words by this spread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_WORDS_SPREAD = 0.09851491494537472;
/// ```
pub const SHARED_WORDS_SPREAD: f64 = 0.09851491494537472;
/// What:
///     The weight of the `sharedWords` signal in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The fitted rule gives the share of common words the second largest positive weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_WORDS_WEIGHT = 0.31701567045697504;
/// ```
pub const SHARED_WORDS_WEIGHT: f64 = 0.31701567045697504;

/// What:
///     The constant term of the fitted rule in
///     `doc/planning/finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json`.
/// Why:
///     The result starts at this value and adds each standardized signal times its weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACE_RULE_CONSTANT = 0.005685044828995132;
/// ```
pub const PLACE_RULE_CONSTANT: f64 = 0.005685044828995132;

/// What:
///     The fraction of words that forms a half in the `lite half` and `lite back half` signals.
/// Why:
///     Step 5 of "The method for places" weighs the best matching half of the shorter place,
///     and the longer place uses half as many words as the shorter one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HALF_SHARE = 0.5;
/// ```
const HALF_SHARE: f64 = 0.5;
/// What:
///     The largest share of the longer place that the `lite back half` signal reads.
/// Why:
///     Step 5 says the share of the longer place is at most all of its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAXIMUM_SHARE = 1.0;
/// ```
const MAXIMUM_SHARE: f64 = 1.0;
/// What:
///     The fewest characters a run needs to count as a shared-word entry.
/// Why:
///     Step 6 defines entries as runs of at least three letters from a to z or digits from 0 to 9.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_SHARED_WORD_CHARS = 3;
/// ```
const MINIMUM_SHARED_WORD_CHARS: usize = 3;

/// What:
///     The raw scores and texts of one pair of places that the rule weighs.
/// Why:
///     One value carries every input from step 5 and both texts,
///     so the signal and result functions take the same record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaceRuleInput = {
///   liteOnce: number[]; secondOnce: number[]; statementScores: number[]; statementWords: number[];
///   backScores: number[]; backWords: number[]; firstText: string; secondText: string;
/// };
/// ```
pub struct PlaceRuleInput<'a> {
    /// The two directional `rerank-3-lite` scores of the `once` question.
    /// Each slice borrows the caller's score list for reading.
    pub lite_once: &'a [f64],
    /// The two directional `rerank-2.5` scores of the `once` question.
    pub second_once: &'a [f64],
    /// One `rerank-3-lite` score for each statement of the shorter place.
    pub statement_scores: &'a [f64],
    /// How many words each statement of the shorter place holds.
    pub statement_words: &'a [usize],
    /// One `rerank-3-lite` score for each statement of the longer place.
    pub back_scores: &'a [f64],
    /// How many words each statement of the longer place holds.
    pub back_words: &'a [usize],
    /// The text of one place,
    /// borrowed as a string slice for reading.
    pub first_text: &'a str,
    /// The text of the other place.
    pub second_text: &'a str,
}

/// What:
///     Every signal of the rule for one pair of places.
/// Why:
///     The result adds each weighted signal,
///     and tests compare each signal with the worked examples before the result is weighed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaceRuleSignals = { liteOnce: number; secondOnce: number; liteHalf: number; liteBackHalf: number; ratio: number; size: number; sharedWords: number };
/// ```
pub struct PlaceRuleSignals {
    /// The average of the two directional `lite once` scores.
    pub lite_once: f64,
    /// The average of the two directional `rerank-2.5 once` scores.
    pub second_once: f64,
    /// The word-weighted best-half score of the shorter place's statements.
    pub lite_half: f64,
    /// The word-weighted best-share score of the longer place's statements.
    pub lite_back_half: f64,
    /// The shorter text's word count divided by the longer text's word count.
    pub ratio: f64,
    /// The natural logarithm of the shorter text's word count.
    pub size: f64,
    /// Common shared-word entries divided by all entries,
    /// or zero when both sets are empty.
    pub shared_words: f64,
}

/// What:
///     Compares two scored statements so the higher score sorts first.
/// Why:
///     Both half signals read statements from the highest score down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareScoreWordsDescending(left, right) { return right.score - left.score; }
/// ```
fn compare_score_words_descending(
    left: &(f64, usize),
    right: &(f64, usize),
) -> Ordering {
    // `total_cmp` gives a total order over every float value, including equal scores.
    return right.0.total_cmp(&left.0);
}

/// What:
///     Checks one signal's score list and word counts and returns their total word count.
/// Why:
///     An empty list or a mismatched pair cannot produce a meaningful signal,
///     so the caller gets an error naming the signal and what to supply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateScoreWords(scores: number[], words: number[], signal: string): number {
///   if (scores.length === 0) throw new Error(`${signal}: empty score list`);
///   if (scores.length !== words.length) throw new Error(`${signal}: length mismatch`);
///   const total = words.reduce((a, b) => a + b, 0);
///   if (total === 0) throw new Error(`${signal}: zero words`);
///   return total;
/// }
/// ```
fn validate_score_words(
    scores: &[f64],
    words: &[usize],
    signal: &str,
) -> Result<usize, String> {
    if scores.is_empty() {
        // `Err` is the failure variant of `Result`, carrying the message as an owned string.
        return Err(format!(
            "{signal}: the score list is empty; provide one score and one word count for each statement"
        ));
    }
    if scores.len() != words.len() {
        return Err(format!(
            "{signal}: got {} scores and {} word counts; provide one score and one word count for each statement",
            scores.len(),
            words.len()
        ));
    }
    let total_words: usize = words.iter().sum();
    if total_words == 0 {
        return Err(format!(
            "{signal}: the word counts add up to zero; provide statements with at least one word"
        ));
    }
    // `Ok` is the success variant of `Result`, carrying the total word count.
    return Ok(total_words);
}

/// What:
///     Averages the two directional scores of one `once` signal.
/// Why:
///     Step 3 and step 4 ask each reranker in both directions and average their two scores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function averagePair(scores: number[], signal: string): number {
///   if (scores.length !== 2) throw new Error(`${signal}: need two scores`);
///   return (scores[0] + scores[1]) / 2;
/// }
/// ```
fn average_pair(
    scores: &[f64],
    signal: &str,
) -> Result<f64, String> {
    if scores.is_empty() {
        return Err(format!(
            "{signal}: the score list is empty; provide the score of each direction"
        ));
    }
    if scores.len() != 2 {
        return Err(format!(
            "{signal}: expected two directional scores, got {}; provide exactly one score per direction",
            scores.len()
        ));
    }
    return Ok((scores[0] + scores[1]) / 2.0);
}

/// What:
///     Computes a word-weighted best score over a share of the statements.
/// Why:
///     Both `lite half` and `lite back half` sort statements by score and count the last chosen statement only in part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function halfScore(scores: number[], words: number[], totalWords: number, share: number): number {
///   const pairs = scores.map((score, i) => [score, words[i]]).sort((a, b) => b[0] - a[0]);
///   const target = totalWords * share;
///   let taken = 0; let sum = 0;
///   for (const [score, count] of pairs) {
///     if (taken >= target) break;
///     const take = Math.min(count, target - taken);
///     sum += score * take; taken += take;
///   }
///   return sum / target;
/// }
/// ```
fn half_score(
    scores: &[f64],
    words: &[usize],
    total_words: usize,
    share: f64,
) -> f64 {
    // `Vec::with_capacity` reserves one pair for each statement score and word count.
    let mut statements: Vec<(f64, usize)> = Vec::with_capacity(scores.len());
    for index in 0..scores.len() {
        statements.push((scores[index], words[index]));
    }
    statements.sort_by(compare_score_words_descending);
    let target_words: f64 = total_words as f64 * share;
    // `f64` starts the running total of words taken from the best statements at zero.
    let mut taken_words: f64 = 0.0;
    // `f64` starts the score-times-words sum at zero.
    let mut weighted_sum: f64 = 0.0;
    for statement in statements.iter() {
        let remaining_words: f64 = target_words - taken_words;
        if remaining_words <= 0.0 {
            break;
        }
        let statement_words: f64 = statement.1 as f64;
        let words_taken: f64 = if statement_words < remaining_words {
            statement_words
        } else {
            remaining_words
        };
        weighted_sum += statement.0 * words_taken;
        taken_words += words_taken;
    }
    return weighted_sum / target_words;
}

/// What:
///     Counts the whitespace-separated words of one text.
/// Why:
///     The ratio and size signals both use the word counts of the two texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordCount(text: string): number { return text.split(/\s+/).filter(Boolean).length; }
/// ```
fn word_count(text: &str) -> usize {
    return text.split_whitespace().count();
}

/// What:
///     Says whether one lower-case character belongs to a shared-word run.
/// Why:
///     A shared-word run keeps only letters from a to z and digits from 0 to 9.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSharedWordCharacter(character: string): boolean {
///   return /[a-z0-9]/.test(character);
/// }
/// ```
fn is_shared_word_character(character: char) -> bool {
    return character.is_ascii_lowercase() || character.is_ascii_digit();
}

/// What:
///     Builds the set of shared-word entries of one text.
/// Why:
///     Lower-casing and splitting into runs of at least three allowed characters gives the entries the share compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sharedWordSet(text: string): Set<string> {
///   const entries = new Set<string>();
///   let run = '';
///   for (const character of text.toLowerCase()) {
///     if (/[a-z0-9]/.test(character)) run += character;
///     else { if (run.length >= 3) entries.add(run); run = ''; }
///   }
///   if (run.length >= 3) entries.add(run);
///   return entries;
/// }
/// ```
fn shared_word_set(text: &str) -> HashSet<String> {
    let lowered: String = text.to_lowercase();
    // `HashSet::new()` makes the empty set of entries for this text.
    let mut entries: HashSet<String> = HashSet::new();
    // `String::new()` makes an empty owned buffer for the current run of allowed characters.
    let mut run: String = String::new();
    // `chars` walks whole Unicode characters, so a letter of more than one byte is never cut in two.
    for character in lowered.chars() {
        if is_shared_word_character(character) {
            run.push(character);
        } else {
            let run_length: usize = run.chars().count();
            if run_length >= MINIMUM_SHARED_WORD_CHARS {
                // `clone` copies the run into the set because clearing the buffer would empty that value too.
                entries.insert(run.clone());
            }
            run.clear();
        }
    }
    let final_run_length: usize = run.chars().count();
    if final_run_length >= MINIMUM_SHARED_WORD_CHARS {
        entries.insert(run);
    }
    return entries;
}

/// What:
///     Computes the share of shared-word entries common to both texts.
/// Why:
///     Step 6 weighs how much vocabulary the two texts share,
///     and two texts with no allowed entries give zero rather than a division by zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sharedWordsShare(first: string, second: string): number {
///   const a = sharedWordSet(first); const b = sharedWordSet(second);
///   let common = 0; for (const entry of a) if (b.has(entry)) common++;
///   const all = a.size + b.size - common;
///   return all === 0 ? 0 : common / all;
/// }
/// ```
fn shared_words_share(
    first_text: &str,
    second_text: &str,
) -> f64 {
    let first_entries: HashSet<String> = shared_word_set(first_text);
    let second_entries: HashSet<String> = shared_word_set(second_text);
    // `usize` counts entries present in both sets.
    let mut common_entries: usize = 0;
    for entry in first_entries.iter() {
        if second_entries.contains(entry) {
            common_entries += 1;
        }
    }
    let all_entries: usize = first_entries.len() + second_entries.len() - common_entries;
    if all_entries == 0 {
        return 0.0;
    }
    return common_entries as f64 / all_entries as f64;
}

/// What:
///     Computes every signal of the rule from one pair's raw scores and texts.
/// Why:
///     Step 6 and the worked-example test both read the same seven named signals,
///     and an empty score list stops with an error rather than a made-up result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeRuleSignals(input: PlaceRuleInput): PlaceRuleSignals
/// ```
pub fn place_rule_signals(input: &PlaceRuleInput) -> Result<PlaceRuleSignals, String> {
    // `?` returns the error early when a `once` score list is not a pair of directional scores.
    let lite_once: f64 = average_pair(input.lite_once, "lite once")?;
    let second_once: f64 = average_pair(input.second_once, "rerank-2.5 once")?;
    let statement_total_words: usize =
        validate_score_words(input.statement_scores, input.statement_words, "lite half")?;
    let lite_half: f64 = half_score(
        input.statement_scores,
        input.statement_words,
        statement_total_words,
        HALF_SHARE,
    );
    let back_total_words: usize =
        validate_score_words(input.back_scores, input.back_words, "lite back half")?;
    let share: f64 = HALF_SHARE * statement_total_words as f64 / back_total_words as f64;
    let back_share: f64 = if share > MAXIMUM_SHARE {
        MAXIMUM_SHARE
    } else {
        share
    };
    let lite_back_half: f64 = half_score(
        input.back_scores,
        input.back_words,
        back_total_words,
        back_share,
    );
    let first_words: usize = word_count(input.first_text);
    let second_words: usize = word_count(input.second_text);
    let shorter_words: usize = if first_words < second_words {
        first_words
    } else {
        second_words
    };
    let longer_words: usize = if first_words > second_words {
        first_words
    } else {
        second_words
    };
    let ratio: f64 = shorter_words as f64 / longer_words as f64;
    let size: f64 = (shorter_words as f64).ln();
    let shared_words: f64 = shared_words_share(input.first_text, input.second_text);
    // `Ok` wraps the seven signals as the successful answer.
    return Ok(PlaceRuleSignals {
        lite_once,
        second_once,
        lite_half,
        lite_back_half,
        ratio,
        size,
        shared_words,
    });
}

/// What:
///     Computes the rule result that step 6 of "The method for places" compares with the cut-off.
/// Why:
///     The signal values and the rule constants are all needed to rank a pair of places,
///     and one function keeps that arithmetic in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeRuleResult(input: PlaceRuleInput): number {
///   const s = placeRuleSignals(input);
///   return PLACE_RULE_CONSTANT
///     + ((s.liteOnce - LITE_ONCE_AVERAGE) / LITE_ONCE_SPREAD * LITE_ONCE_WEIGHT)
///     + ((s.secondOnce - SECOND_ONCE_AVERAGE) / SECOND_ONCE_SPREAD * SECOND_ONCE_WEIGHT)
///     + ...;
/// }
/// ```
pub fn place_rule_result(input: &PlaceRuleInput) -> Result<f64, String> {
    let signals: PlaceRuleSignals = place_rule_signals(input)?;
    // `f64` starts the result at the rule's constant term.
    let mut result: f64 = PLACE_RULE_CONSTANT;
    result += (signals.lite_once - LITE_ONCE_AVERAGE) / LITE_ONCE_SPREAD * LITE_ONCE_WEIGHT;
    result += (signals.second_once - SECOND_ONCE_AVERAGE) / SECOND_ONCE_SPREAD * SECOND_ONCE_WEIGHT;
    result += (signals.lite_half - LITE_HALF_AVERAGE) / LITE_HALF_SPREAD * LITE_HALF_WEIGHT;
    result += (signals.lite_back_half - LITE_BACK_HALF_AVERAGE) / LITE_BACK_HALF_SPREAD
        * LITE_BACK_HALF_WEIGHT;
    result += (signals.ratio - RATIO_AVERAGE) / RATIO_SPREAD * RATIO_WEIGHT;
    result += (signals.size - SIZE_AVERAGE) / SIZE_SPREAD * SIZE_WEIGHT;
    result +=
        (signals.shared_words - SHARED_WORDS_AVERAGE) / SHARED_WORDS_SPREAD * SHARED_WORDS_WEIGHT;
    // `Ok` wraps the final weighted sum as the successful answer.
    return Ok(result);
}

/// What:
///     Unit controls for the place rule's signals and result.
/// Why:
///     Every signal formula and the fitted result are checked against all worked examples,
///     beside the single-statement,
///     equal-score,
///     empty-list and multi-byte cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // placeRule.test.ts
/// ```
#[cfg(test)]
#[path = "place_rule_tests.rs"]
mod tests;

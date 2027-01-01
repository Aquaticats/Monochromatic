// Gives the Compose wrappers of the player's screens the same Sp table the Slint wrappers use for each bench text
// scale, so both sides draw the same lengths.
package dev.monochromatic.conformance

// What: `BENCH_TEXT_FROM` is the Slint `BenchText.from` row at 100 percent.
// Why: at 100 percent the table is the identity, so every size stays its base logical pixel value.
//
// In TS you'd write (pseudocode):
// ```ts
// const BENCH_TEXT_FROM = [8, 10, 12, 14, 18, 20, 24, 30, 100];
// ```
private val BENCH_TEXT_FROM: List<Float> =
    listOf(8.0f, 10.0f, 12.0f, 14.0f, 18.0f, 20.0f, 24.0f, 30.0f, 100.0f)

// What: `BENCH_TEXT_AT130` is the Slint `BenchText.at130` row for 130 percent text.
// Why: the Slint wrapper draws these lengths at 130 percent, so the Compose wrapper must draw the same.
//
// In TS you'd write (pseudocode):
// ```ts
// const BENCH_TEXT_AT130 = [10.4, 13.0, 15.6, 18.8, 21.6, 23.6, 26.4, 30.0, 100.0];
// ```
private val BENCH_TEXT_AT130: List<Float> =
    listOf(10.4f, 13.0f, 15.6f, 18.8f, 21.6f, 23.6f, 26.4f, 30.0f, 100.0f)

// What: `BENCH_TEXT_AT200` is the Slint `BenchText.at200` row for 200 percent text.
// Why: the Slint wrapper draws these lengths at 200 percent, so the Compose wrapper must draw the same.
//
// In TS you'd write (pseudocode):
// ```ts
// const BENCH_TEXT_AT200 = [16.0, 20.0, 24.0, 26.0, 30.0, 34.0, 36.0, 38.0, 100.0];
// ```
private val BENCH_TEXT_AT200: List<Float> =
    listOf(16.0f, 20.0f, 24.0f, 26.0f, 30.0f, 34.0f, 36.0f, 38.0f, 100.0f)

// What: `benchTextTable(textScale)` returns the Sp `to` row the bench's Slint side uses at `textScale`.
// Why: `shared/bench_text_scale.slint` picks the same row from the same factor, so both sides get the same numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// function benchTextTable(textScale: number): number[] {
//   if (textScale <= 1.0) return BENCH_TEXT_FROM;
//   if (textScale > 1.5) return BENCH_TEXT_AT200;
//   return BENCH_TEXT_AT130;
// }
// ```
internal fun benchTextTable(textScale: Float): List<Float> = when {
    // At or below 100 percent the Slint BenchText.of returns each base size unchanged.
    textScale <= 1.0f -> BENCH_TEXT_FROM
    // Above 150 percent the Slint BenchText.of uses the 200 percent row.
    textScale > 1.5f -> BENCH_TEXT_AT200
    // Between them the Slint BenchText.of uses the 130 percent row.
    else -> BENCH_TEXT_AT130
}

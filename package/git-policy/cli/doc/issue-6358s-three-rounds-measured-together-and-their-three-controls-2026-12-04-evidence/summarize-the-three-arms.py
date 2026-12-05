#!/usr/bin/env python3
"""What:
  Reads the raw samples `measure-three-arms-against-real-git.py` wrote, and prints every figure the page reports: the
  spread, each round's three times, the three ratios the page quotes (main's tip over real Git, main's tip over the tree
  before issue 6358's three merges, and the spread of one arm against itself), the rule's verdict for main's tip, and
  each shape's time split by the phases and by the steps the commit's own record names.

Why:
  A ratio with no range says nothing and a split with no arithmetic behind it cannot be checked (`AGENTS.md` rules `TVC`
  and `QBN`). This script is that arithmetic, so a reader can run it on the kept samples and get the page's numbers.
  The `before` arm's own split is printed beside main's, because what the three merges bought is a difference of two
  splits and not only of two totals.

How:
  `python3 summarize-the-three-arms.py <samples.json> [--shape NAME] [--compact <small file>]`

 In TS you'd write (pseudocode):
 ```ts
 for (const shape of document.shapes) print(shape.name, rounds(shape).map((r) => [r.ratio, r.ratioMainOverBefore]), phases(shape));
 ```

Unapproved and non-final: the owner declares completion.
"""

# `argparse` reads the samples' path and the optional shape filter, the way a TypeScript `parseArgs` call does.
import argparse
# `json` parses the samples document, the way `JSON.parse` does.
import json
# `statistics` gives the middle reading of a set, the way a `median` helper does.
import statistics

# The phase names a commit's own timing record carries, in the order the record spends them.
PHASES = (
    "routeMs",
    "prepareMs",
    "buildMs",
    "provisionMs",
    "submitMs",
    "afterLandingMs",
    "gateMs",
    "handoffMs",
    "closingMs",
    "otherMs",
    "totalMs",
)

# The keys a shape's compact record keeps beside its rounds, so the committed small file holds every figure the page
# quotes and nothing of the per-round ledgers the full samples keep.
COMPACT_SHAPE_KEYS = (
    "median_ratio",
    "ratio_range",
    "median_delta_ms",
    "delta_range_ms",
    "median_ratio_main_over_before",
    "ratio_main_over_before_range",
    "median_ratio_before_over_native",
    "ratio_before_over_native_range",
    "rounds_inside",
    "rounds_inside_before",
    "rounds_total",
    "rounds_with_one_tree",
)


def phase_split(rounds, timing_field="timing"):
    """Each phase's middle and range over the wrapped rounds of one shape, in milliseconds."""
    # What: the phase figures gathered under their own names.
    # Why:  the page quotes each phase's own middle, so the arithmetic names them one at a time.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const split: Record<string, {medianMs: number; rangeMs: [number, number]}> = {};
    # ```
    split = {}
    for phase in PHASES:
        values = [row[timing_field][phase] for row in rounds if row[timing_field] is not None and phase in row[timing_field]]
        if len(values) == 0:
            continue
        split[phase] = {
            "median_ms": statistics.median(values),
            "range_ms": [min(values), max(values)],
        }
    return split


def named_costs(rounds, member, member_field, timing_field="timing"):
    """The steps or preparation parts a record names, one reading per round, ordered by the middle round's own figure.

    A step can run several times in one round, so its figures are added inside the round first: what a round paid under
    one name is what the split is asked for, and a total over rounds alone would hide that.
    """
    # What: every figure one step earned, kept per step name across the rounds.
    # Why:  the middle is taken per step over the rounds, and a step missing from one round is not a zero.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const perRound: Record<string, number[]> = {};
    # ```
    per_round = {}
    for row in rounds:
        record = row[timing_field]
        if record is None:
            continue
        found = record.get(member)
        totals = {}
        if isinstance(found, list):
            for step in found:
                name = step.get("name", "?")
                totals[name] = totals.get(name, 0) + step.get(member_field, 0)
        if isinstance(found, dict):
            for name, figures in found.items():
                totals[name] = totals.get(name, 0) + figures.get(member_field, 0)
        for name, figure in totals.items():
            per_round.setdefault(name, []).append(figure)
    ordered = []
    for name, figures in per_round.items():
        ordered.append((name, statistics.median(figures), len(figures), sum(figures)))
    ordered.sort(key=lambda item: item[1], reverse=True)
    return ordered


def ratio_line(label, values):
    """One ratio's middle and range over the rounds, printed so a reader sees both."""
    if len(values) == 0:
        return "  {}: no rounds".format(label)
    return "  {}: median {:.4f} range {:.4f} to {:.4f}".format(
        label,
        statistics.median(values),
        min(values),
        max(values),
    )


def main():
    """Prints one shape's rounds, its spread and its split, then the next shape's."""
    parser = argparse.ArgumentParser()
    parser.add_argument("samples")
    parser.add_argument("--shape")
    # A file that receives the figures without the per-round timing ledgers, which is the part small enough to commit
    # beside the page: the ledgers stay in the run's own kept samples, which a reader of the repository cannot open.
    parser.add_argument("--compact")
    options = parser.parse_args()
    with open(options.samples, encoding="utf-8") as handle:
        document = json.load(handle)
    if options.compact is not None:
        compact = {
            "binary": document["binary"],
            "binary_before": document.get("binary_before"),
            "spread_rounds": document["spread_rounds"],
            "paired_rounds": document["paired_rounds"],
            "plant_milliseconds": document.get("plant_milliseconds"),
            "shapes": [],
        }
        for shape in document["shapes"]:
            trimmed = {
                "shape": shape["shape"],
                "reason": shape["reason"],
                "spread": shape["spread"],
                "spread_ratios": shape["spread_ratios"],
                "failed_rounds": shape["failed_rounds"],
            }
            for key in COMPACT_SHAPE_KEYS:
                if key in shape:
                    trimmed[key] = shape[key]
            trimmed["rounds"] = []
            for item in shape["rounds"]:
                trimmed["rounds"].append({
                    "round": item["round"],
                    "native_ms": item["native_ms"],
                    "main_ms": item["main_ms"],
                    "before_ms": item["before_ms"],
                    "delta_ms": item["delta_ms"],
                    "limit_ms": item["limit_ms"],
                    "ratio": item["ratio"],
                    "inside": item["inside"],
                    "inside_before": item["inside_before"],
                    "ratio_main_over_before": item["ratio_main_over_before"],
                    "ratio_before_over_native": item["ratio_before_over_native"],
                    "same_tree": item["same_tree"],
                    "corrected": item["corrected"],
                    "answered_by_the_service": item["answer"] is not None,
                })
            # The named costs a round of this shape paid, one reading per round, which is what the page's split quotes;
            # the record's own step list of every round stays in the run's full samples.
            trimmed["step_medians_ms"] = {name: middle for name, middle, _rounds, _total in named_costs(shape["rounds"], "steps", "durationMs")}
            trimmed["prepare_span_medians_ms"] = {name: middle for name, middle, _rounds, _total in named_costs(shape["rounds"], "prepareSpans", "totalMs")}
            trimmed["prepare_part_medians_ms"] = {name: middle for name, middle, _rounds, _total in named_costs(shape["rounds"], "prepareParts", "ms")}
            trimmed["step_medians_before_ms"] = {name: middle for name, middle, _rounds, _total in named_costs(shape["rounds"], "steps", "durationMs", "timing_before")}
            trimmed["prepare_span_medians_before_ms"] = {name: middle for name, middle, _rounds, _total in named_costs(shape["rounds"], "prepareSpans", "totalMs", "timing_before")}
            compact["shapes"].append(trimmed)
        with open(options.compact, "w", encoding="utf-8") as handle:
            handle.write(json.dumps(compact, indent=1) + "\n")
        print("wrote {}".format(options.compact))
    print("binary (main's tip): {}".format(document["binary"]))
    print("binary (tree before the three merges): {}".format(document.get("binary_before")))
    print("spread rounds: {} paired rounds: {} planted: {} ms".format(document["spread_rounds"], document["paired_rounds"], document.get("plant_milliseconds")))
    for shape in document["shapes"]:
        if options.shape is not None and shape["shape"] != options.shape:
            continue
        print("\n=== {} ({})".format(shape["shape"], shape["reason"]))
        for role, arm in sorted(shape["spread"].items()):
            print("  spread arm {}: ms {} median {} range {}".format(role, arm["ms"], arm["median_ms"], arm["spread"]))
        print("  spread pair ratios: {}".format(shape["spread_ratios"]))
        if len(shape["spread_ratios"]) > 0:
            print("  spread ratio median {:.4f} range {}".format(statistics.median(shape["spread_ratios"]), [min(shape["spread_ratios"]), max(shape["spread_ratios"])]))
        for item in shape["rounds"]:
            print(
                "  round {}: native {:.1f} main {:.1f} before {:.1f} delta {:.1f} limit {:.1f} ratio {:.4f} inside {} | before delta {:.1f} inside {} | main/before {:.4f} | same_tree {} corrected {}".format(
                    item["round"],
                    item["native_ms"],
                    item["main_ms"],
                    item["before_ms"],
                    item["delta_ms"],
                    item["limit_ms"],
                    item["ratio"],
                    item["inside"],
                    item["delta_before_ms"],
                    item["inside_before"],
                    item["ratio_main_over_before"],
                    item["same_tree"],
                    item["corrected"],
                )
            )
        if len(shape["rounds"]) > 0:
            print("  delta (main over native) median {:.1f} range {}".format(shape["median_delta_ms"], shape["delta_range_ms"]))
            print(ratio_line("main over native", [item["ratio"] for item in shape["rounds"]]))
            print(ratio_line("main over before", [item["ratio_main_over_before"] for item in shape["rounds"]]))
            print(ratio_line("before over native", [item["ratio_before_over_native"] for item in shape["rounds"]]))
            print(ratio_line("spread of one arm against itself", shape["spread_ratios"]))
            print("  rounds inside the rule (main's tip) {} of {}".format(shape["rounds_inside"], shape["rounds_total"]))
            print("  rounds inside the rule (the tree before the three) {} of {}".format(shape["rounds_inside_before"], shape["rounds_total"]))
            print("  rounds all three arms landed one tree {} of {}".format(shape["rounds_with_one_tree"], shape["rounds_total"]))
        if len(shape["failed_rounds"]) > 0:
            print("  failed rounds: {}".format(shape["failed_rounds"]))
        print("  --- main's tip, split by its own record")
        for phase, figures in phase_split(shape["rounds"]).items():
            print("  phase {:14} median {:8.1f} range {}".format(phase, figures["median_ms"], figures["range_ms"]))
        for name, middle, rounds_named, total in named_costs(shape["rounds"], "steps", "durationMs")[:14]:
            print("  step {:44} median per round {:8.1f} ms  in {} of {} rounds  total {:9.1f} ms".format(name, middle, rounds_named, len(shape["rounds"]), total))
        for name, middle, rounds_named, total in named_costs(shape["rounds"], "prepareSpans", "totalMs")[:14]:
            print("  seam {:44} median per round {:8.1f} ms  in {} of {} rounds  total {:9.1f} ms".format(name, middle, rounds_named, len(shape["rounds"]), total))
        for name, middle, rounds_named, total in named_costs(shape["rounds"], "prepareParts", "ms")[:14]:
            print("  prepare part {:40} median per round {:8.1f} ms  in {} of {} rounds  total {:9.1f} ms".format(name, middle, rounds_named, len(shape["rounds"]), total))
        print("  --- the tree before the three, split by its own record")
        for phase, figures in phase_split(shape["rounds"], "timing_before").items():
            print("  phase {:14} median {:8.1f} range {}".format(phase, figures["median_ms"], figures["range_ms"]))
        for name, middle, rounds_named, total in named_costs(shape["rounds"], "steps", "durationMs", "timing_before")[:14]:
            print("  step {:44} median per round {:8.1f} ms  in {} of {} rounds  total {:9.1f} ms".format(name, middle, rounds_named, len(shape["rounds"]), total))
        for name, middle, rounds_named, total in named_costs(shape["rounds"], "prepareSpans", "totalMs", "timing_before")[:14]:
            print("  seam {:44} median per round {:8.1f} ms  in {} of {} rounds  total {:9.1f} ms".format(name, middle, rounds_named, len(shape["rounds"]), total))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

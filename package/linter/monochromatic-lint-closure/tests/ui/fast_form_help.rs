// edition:2024
// The help names the fast form for the callee each closure stands at.
// The last case is a callee the rule does not know: its help says the replacement must do no more work.

use std::collections::BTreeMap;

struct Packet {
    end: u64,
}

fn reported_search_by_key() {
    let packets = vec![Packet { end: 1 }, Packet { end: 2 }];
    let target = 1u64;
    // verdict: reported
    let _ = packets.partition_point(|packet| packet.end <= target);
}

fn reported_step_by() {
    let mut marks: BTreeMap<u32, u32> = BTreeMap::new();
    marks.insert(1, 1);
    let mut keep = false;
    // verdict: reported
    marks.retain(|_, _| {
        keep = !keep;
        return keep;
    });
}

fn reported_list_of_keys() {
    let mut items = vec![1u32, 2];
    let rank = [1u32, 0];
    // verdict: reported
    items.sort_by_key(|item| rank[*item as usize]);
}

fn reported_one_pass() {
    let mut items = vec![1u32, 2];
    let limit = 1;
    // verdict: reported
    items.retain(|item| *item <= limit);
}

fn reported_let_else() {
    let value: Option<u32> = Some(1);
    let message = String::from("none");
    // verdict: reported
    let _ = value.ok_or_else(|| message.clone());
}

fn reported_match_option() {
    let value: Option<u32> = Some(1);
    let add = 2;
    // verdict: reported
    let _ = value.map(|x| x + add);
}

fn reported_loop_over_all() {
    let items = vec![1u32, 2];
    let mut total = 0u32;
    // verdict: reported
    items.iter().for_each(|x| total += x);
}

fn reported_map_before_collect() {
    let values = [1u16, 2, 3];
    let setting = 2i32;
    let _: Vec<i32> = values
        .iter()
        // verdict: reported
        .map(|value| i32::from(*value) + setting)
        .collect();
}

fn reported_filter_map_before_sum() {
    let values = [1i32, 2, 3];
    let limit = 1i32;
    let _: i32 = values
        .iter()
        // verdict: reported
        .filter_map(|value| (*value > limit).then_some(*value))
        .sum();
}

fn reported_flat_map_before_extend() {
    let values = [1i32, 2];
    let copies = 2usize;
    let mut out: Vec<i32> = Vec::new();
    out.extend(
        values
            .iter()
            // verdict: reported
            .flat_map(|value| std::iter::repeat(*value).take(copies)),
    );
}

fn apply<F: FnOnce() -> usize>(f: F) -> usize {
    return f();
}

fn reported_unknown_callee() {
    let n = 1;
    // verdict: reported
    let _ = apply(|| n + 1);
}

fn main() {}

//! The search against made-up storages:
//! bytes per second as a function of the readers.

use super::ReaderCount;

/// Runs the search for `windows` windows and returns the readers allowed in each.
fn search(
    most: usize,
    windows: usize,
    rate: impl Fn(usize) -> f64,
) -> Vec<usize> {
    let mut count = ReaderCount::new(most);
    let mut allowed: Vec<usize> = vec![count.allowed()];
    for _window in 0..windows {
        let now: usize = count.allowed();
        allowed.push(count.next(rate(now)));
    }
    return allowed;
}

/// Windows of the last hundred in which each number of readers was allowed.
fn share(
    allowed: &[usize],
    readers: usize,
) -> usize {
    return allowed
        .iter()
        .rev()
        .take(100)
        .filter(|now| return **now == readers)
        .count();
}

#[test]
fn a_storage_that_loses_with_a_second_reader_keeps_one() {
    // One head: a second reader makes it seek.
    let allowed = search(28, 300, |readers| {
        return if readers == 1 { 150.0 } else { 60.0 };
    });
    assert!(share(&allowed, 1) >= 85, "{allowed:?}");
    assert!(
        allowed.iter().all(|readers| return *readers <= 2),
        "{allowed:?}"
    );
}

#[test]
fn a_storage_that_answers_one_request_at_a_time_keeps_one() {
    // As fast with any number: more are not needed.
    let allowed = search(28, 300, |_readers| return 30.0);
    assert!(share(&allowed, 1) >= 85, "{allowed:?}");
    assert!(
        allowed.iter().all(|readers| return *readers <= 2),
        "{allowed:?}"
    );
}

#[test]
fn a_storage_with_a_limit_settles_at_the_limit() {
    // Six requests at once are answered, more wait.
    let allowed = search(28, 300, |readers| return 10.0 * readers.min(6) as f64);
    assert!(share(&allowed, 6) >= 70, "{allowed:?}");
}

#[test]
fn a_fast_drive_has_every_core_at_work_after_a_handful_of_windows() {
    let allowed = search(28, 300, |readers| return 100.0 * readers as f64);
    assert_eq!(&allowed[..7], &[1, 2, 4, 8, 16, 28, 28], "{allowed:?}");
    assert!(share(&allowed, 28) >= 85, "{allowed:?}");
}

#[test]
fn readers_are_taken_away_when_the_rate_falls() {
    let mut count = ReaderCount::new(8);
    for _window in 0..20 {
        let now: usize = count.allowed();
        count.next(100.0 * now as f64);
    }
    assert_eq!(count.allowed(), 8);
    // The storage now does far better with few readers than it just did with many.
    for _window in 0..60 {
        let now: usize = count.allowed();
        count.next(if now <= 2 { 200.0 } else { 200.0 / now as f64 });
    }
    assert!(count.allowed() <= 3, "{} readers stayed", count.allowed());
}

/// Where rates jump:
/// the windows of a walk on a busy machine,
/// each with few answers.
/// Feeds one rate per window and returns the readers allowed in each window.
fn fed(
    count: &mut ReaderCount,
    windows: usize,
    rate: impl Fn(usize) -> f64,
) -> Vec<usize> {
    let mut allowed: Vec<usize> = Vec::new();
    for _window in 0..windows {
        let now: usize = count.allowed();
        allowed.push(count.next(rate(now)));
    }
    return allowed;
}

/// Five answers a second for each reader:
/// a storage that only waits.
fn only_waits(readers: usize) -> f64 {
    return 5.0 * readers as f64;
}

/// A search whose first window was lucky,
/// so its trial of two did not pay and it now tries four.
fn after_a_lucky_first_window() -> ReaderCount {
    let mut count = ReaderCount::for_rates_that_jump(32);
    count.next(9.0);
    count.next(10.0);
    assert_eq!(
        count.allowed(),
        4,
        "the trial of two did not pay, so four are tried"
    );
    return count;
}

/// Answers a second on a distant share:
/// two askers are no faster than one,
/// four are faster and many are far faster.
fn distant_share_rate(readers: usize) -> f64 {
    return match readers {
        1 | 2 => 2.0,
        4 => 4.0,
        8 => 15.0,
        _ => 24.0,
    };
}

/// Answers a second on a hard disk that serves one request at a time:
/// more askers bring nothing at all.
fn hard_disk_rate(_readers: usize) -> f64 {
    return 20.0;
}

#[test]
fn where_rates_jump_two_that_bring_nothing_try_four_and_a_share_doubles_on() {
    let mut count = ReaderCount::for_rates_that_jump(32);
    count.next(distant_share_rate(1));
    assert_eq!(count.allowed(), 2);
    count.next(distant_share_rate(2));
    assert_eq!(count.allowed(), 4, "two brought nothing, so four are tried");
    count.next(distant_share_rate(4));
    assert_eq!(count.allowed(), 8, "four paid off, so the doubling goes on");
    count.next(distant_share_rate(8));
    assert_eq!(count.allowed(), 16);
}

#[test]
fn where_rates_jump_a_hard_disk_that_gains_nothing_at_four_ends_on_one() {
    let mut count = ReaderCount::for_rates_that_jump(32);
    count.next(hard_disk_rate(1));
    assert_eq!(count.allowed(), 2);
    count.next(hard_disk_rate(2));
    assert_eq!(count.allowed(), 4, "two brought nothing, so four are tried");
    count.next(hard_disk_rate(4));
    assert_eq!(
        count.allowed(),
        1,
        "four brought nothing either, so it returns to one"
    );
    count.next(hard_disk_rate(1));
    assert_eq!(count.allowed(), 1);
}

#[test]
fn where_rates_jump_a_trial_that_fell_below_half_keeps_one() {
    let mut count = ReaderCount::for_rates_that_jump(32);
    count.next(10.0);
    assert_eq!(count.allowed(), 2);
    count.next(4.0);
    assert_eq!(count.allowed(), 1, "a trial below half is a fall");
}

#[test]
fn where_rates_jump_a_trial_that_did_not_pay_does_not_end_the_doubling() {
    let mut count = after_a_lucky_first_window();
    // The rest, then 2, 4, 8, 16 and 32.
    let allowed = fed(&mut count, 16, only_waits);
    assert_eq!(count.allowed(), 32, "{allowed:?}");
}

#[test]
fn where_rates_jump_one_lucky_window_does_not_set_the_rate_to_beat() {
    // The trial of two falls below half, so the search stays on one and rests.
    let mut count = ReaderCount::for_rates_that_jump(32);
    count.next(9.0);
    count.next(4.0);
    assert_eq!(count.allowed(), 1);
    // The rest, the last window of it twice as fast as the others.
    fed(&mut count, 9, only_waits);
    count.next(10.0);
    assert_eq!(count.allowed(), 1);
    count.next(only_waits(1));
    assert_eq!(count.allowed(), 2, "the next trial begins");
    count.next(only_waits(2));
    assert_eq!(
        count.allowed(),
        4,
        "two paid off against the usual rate of one"
    );
}

#[test]
fn where_rates_jump_one_slow_window_takes_no_reader() {
    let mut count = ReaderCount::for_rates_that_jump(8);
    fed(&mut count, 5, only_waits);
    assert_eq!(count.allowed(), 8);
    count.next(0.6 * only_waits(8));
    assert_eq!(count.allowed(), 8);
}

#[test]
fn where_rates_jump_readers_that_bring_nothing_are_still_taken_away() {
    let mut count = ReaderCount::for_rates_that_jump(16);
    fed(&mut count, 6, only_waits);
    assert_eq!(count.allowed(), 16);
    let allowed = fed(&mut count, 400, |_readers| return only_waits(16));
    assert_eq!(allowed.last(), Some(&1), "{allowed:?}");
}

#[test]
fn where_rates_jump_a_storage_that_loses_with_a_second_reader_keeps_one() {
    let mut count = ReaderCount::for_rates_that_jump(32);
    let allowed = fed(&mut count, 300, |readers| {
        return if readers == 1 { 150.0 } else { 60.0 };
    });
    assert!(share(&allowed, 1) >= 85, "{allowed:?}");
    assert!(
        allowed.iter().all(|readers| return *readers <= 2),
        "{allowed:?}"
    );
}

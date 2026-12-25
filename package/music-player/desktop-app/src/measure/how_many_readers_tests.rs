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

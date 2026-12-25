//! How many files a storage is asked for at once,
//! found by trying.
//!
//! It starts with one reader and adds readers while the bytes per second of all of them together
//! still rise,
//! takes them away when more do not help or the rate falls,
//! and remembers nothing
//! across storages.
//! While it rises it doubles,
//! so that a fast drive has every core at work after
//! a handful of short windows.

/// Readers added are worth it when the rate rises by this share of what they would bring if each
/// brought as much as those before.
/// The same measure says whether readers can go.
const WORTH: f64 = 0.25;
/// A rate below this share of the last one is a fall.
const FELL: f64 = 0.7;
/// Windows to stay put between two trials.
const REST: u32 = 10;
/// As `FELL`,
/// where a window holds few answers and so its rate jumps.
const FELL_WHEN_RATES_JUMP: f64 = 0.5;
/// The share of the newest window in the rate to beat,
/// where rates jump.
const NEWEST_SHARE_WHEN_RATES_JUMP: f64 = 0.3;

/// What is being tried in the window that runs now.
#[derive(Clone, Copy)]
enum Trial {
    /// Nothing:
    /// the kept number of readers is at work.
    Kept,
    /// More readers than kept.
    /// This many readers,
    /// more than kept.
    More(
        /// The value this variant carries.
        usize,
    ),
    /// Fewer readers than kept.
    /// This many readers,
    /// fewer than kept.
    Fewer(
        /// The value this variant carries.
        usize,
    ),
}

/// True when going from `fewer` readers to `more` raised the rate enough to keep the extra ones.
fn worth_it(fewer: usize, more: usize, fewer_rate: f64, more_rate: f64) -> bool {
    // What:     `as f64` turns the whole numbers into fractions.
    // Why:      The share that extra readers would bring is a fraction, and one of 28 is small.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return moreRate > fewerRate * (1 + WORTH * (more - fewer) / fewer);
    // ```
    return more_rate > fewer_rate * (1.0 + WORTH * (more - fewer) as f64 / fewer as f64);
}

/// The search for the number of readers.
pub(crate) struct ReaderCount {
    /// Never more than this.
    most: usize,
    /// The number that paid off so far.
    kept: usize,
    /// Bytes per second measured with the kept number;
    /// zero before the first window.
    rate: f64,
    /// What the running window tries.
    trial: Trial,
    /// True until the first trial that did not pay off.
    doubling: bool,
    /// Windows left before the next trial.
    rest: u32,
    /// The next rested trial goes up when true,
    /// down when false.
    up_next: bool,
    /// True when the rate of one window differs much from the next with the same readers
    /// (`ReaderCount::for_rates_that_jump`).
    rates_jump: bool,
}

/// The one step:
/// a window's rate goes in,
/// the number of readers for the next window comes out.
impl ReaderCount {
    /// A search that starts with one reader and never exceeds `most`.
    pub(crate) fn new(most: usize) -> ReaderCount {
        // What:     a record literal; `most.max(1)` is at least one.
        // Why:      Without any reader nothing would ever be measured.
        let arm: String = std::env::var("MP_ARM").unwrap_or_default();
        let fixed: usize = arm.strip_prefix("fixed").and_then(|rest| return rest.parse().ok()).filter(|_| return most == 32).unwrap_or(0);
        return ReaderCount {
            most: most.max(1),
            kept: fixed.max(1),
            rate: 0.0,
            trial: Trial::Kept,
            doubling: true,
            rest: if fixed > 0 { u32::MAX } else { 0 },
            rates_jump: false,
            up_next: true,
        };
    }

    /// As `new`,
    /// for readers whose rate differs much from one window to the next with the same number of them,
    /// as the walk's askers of folders do:
    /// a window holds two to six answers for each asker.
    /// More readers are then tried by doubling every time,
    /// the rate to beat follows the newest window only in part,
    /// and only a fall to half takes a reader away.
    pub(crate) fn for_rates_that_jump(most: usize) -> ReaderCount {
        // What:     `..ReaderCount::new(most)` takes every other field from that record.
        // Why:      Only how the rates are compared differs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { ...newReaderCount(most), ratesJump: true };
        // ```
        return ReaderCount { rates_jump: true, ..ReaderCount::new(most) };
    }

    /// Readers allowed in the window that runs now.
    pub(crate) fn allowed(&self) -> usize {
        // What:     `match` picks the number out of the trial.
        // Why:      A trial overrides the kept number while it runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return trial.readers ?? kept;
        // ```
        return match self.trial {
            Trial::Kept => self.kept,
            Trial::More(readers) | Trial::Fewer(readers) => readers,
        };
    }

    /// Takes the bytes per second of the window that just ended and returns the readers for the next.
    pub(crate) fn next(&mut self, rate: f64) -> usize {
        return self.next_with_window(rate, false);
    }

    /// As `next`,
    /// for a window whose end the answers set:
    /// its time had passed before the answers a window wants had come,
    /// so the drive answered fewer answers in its time than askers it allows.
    /// Where rates jump,
    /// a drive can answer two askers no faster than one and many far faster,
    /// so a trial that brought nothing tries twice as many readers before ending the doubling.
    pub(crate) fn next_when_the_answers_set_the_window(&mut self, rate: f64) -> usize {
        return self.next_with_window(rate, true);
    }

    /// The one step,
    /// for a window the answers or the time ended.
    fn next_with_window(&mut self, rate: f64, answers_set_the_window: bool) -> usize {
        // TEMPORARY: the arm before this change, and the simpler rule, for the bench's arms.
        let arm = std::env::var("MP_ARM");
        let before: bool = matches!(arm.as_deref(), Ok("before"));
        let simple: bool = matches!(arm.as_deref(), Ok("simple"));
        match self.trial {
            Trial::More(readers) => {
                if worth_it(self.kept, readers, self.rate, rate) {
                    self.kept = readers;
                    self.rate = rate;
                    self.try_more();
                } else if !before
                    && self.rates_jump
                    && self.kept == 1
                    && self.doubling
                    && readers < self.most
                    && rate >= self.rate * FELL_WHEN_RATES_JUMP
                    && (simple && readers == 2 || !simple && answers_set_the_window)
                {
                    // What:     a trial of more readers brought nothing while the drive was slow to answer,
                    //           so the next window asks twice as many.
                    // Why:      requests on one connection can wait for each other until enough are out at once,
                    //           and two then gain nothing while four or eight gain much.
                    if simple {
                        // Keep two as the number to beat, so four's gain over two is not judged against one.
                        self.kept = readers;
                        self.rate = rate;
                    }
                    self.trial = Trial::More((readers * 2).min(self.most));
                } else {
                    // What:     the first trial that does not pay ends the doubling and, after a doubling
                    //           overshot, walks back down.
                    // Why:      Doubling can pass the number that was enough.
                    let overshot: bool = self.doubling;
                    self.doubling = false;
                    if overshot && self.kept > 1 {
                        self.trial = Trial::Fewer(self.kept - 1);
                    } else {
                        self.stay();
                    }
                }
            }
            Trial::Fewer(readers) => {
                if !worth_it(readers, self.kept, rate, self.rate) {
                    self.kept = readers;
                    if readers > 1 {
                        self.trial = Trial::Fewer(readers - 1);
                    } else {
                        self.stay();
                    }
                } else {
                    self.stay();
                }
            }
            Trial::Kept => {
                if self.rate == 0.0 {
                    self.rate = rate;
                    self.try_more();
                } else if rate < self.rate * if self.rates_jump { FELL_WHEN_RATES_JUMP } else { FELL } && self.kept > 1 {
                    self.kept -= 1;
                    self.rate = rate;
                    self.rest = REST;
                } else {
                    // The files differ, so the rate to beat follows what is measured now.
                    // Where rates jump, one lucky window must not set the bar for the next trial.
                    self.rate = if self.rates_jump {
                        self.rate * (1.0 - NEWEST_SHARE_WHEN_RATES_JUMP) + rate * NEWEST_SHARE_WHEN_RATES_JUMP
                    } else {
                        rate
                    };
                    if self.rest > 0 {
                        self.rest -= 1;
                    } else if self.up_next || self.kept == 1 {
                        self.up_next = false;
                        self.try_more();
                    } else {
                        self.up_next = true;
                        self.trial = Trial::Fewer(self.kept - 1);
                    }
                }
            }
        }
        return self.allowed();
    }

    /// Starts a trial with more readers,
    /// when there is room for more.
    fn try_more(&mut self) {
        if self.kept >= self.most {
            self.stay();
            return;
        }
        // What:     an `if` used as a value: double while still doubling, else add one.
        // Why:      See the file's first lines.
        let readers: usize = if self.doubling || self.rates_jump {
            (self.kept * 2).min(self.most)
        } else {
            self.kept + 1
        };
        self.trial = Trial::More(readers);
    }

    /// Ends the trials for a while.
    fn stay(&mut self) {
        self.trial = Trial::Kept;
        self.rest = REST;
    }
}

/// Declares the tests of the search.
#[cfg(test)]
#[path = "how_many_readers_tests.rs"]
mod tests;

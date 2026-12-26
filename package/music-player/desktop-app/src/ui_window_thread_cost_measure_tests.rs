//! The ignored measurement that prints what the window's thread pays at 100,000 and 1,000,000 tracks.

/// Import the parent test module's allocator counters,
/// window helpers and constants.
use super::*;

/// The median,
/// the smallest and the largest of `times`,
/// in milliseconds.
fn spread(mut times: Vec<Duration>) -> (f64, f64, f64) {
    times.sort();
    let milliseconds = |at: usize| return times[at].as_secs_f64() * 1000.0;
    return (
        milliseconds(times.len() / 2),
        milliseconds(0),
        milliseconds(times.len() - 1),
    );
}

#[test]
#[ignore = "a measurement, run by name"]
fn measure_what_the_window_thread_pays() {
    let app = window();
    for artists in [100, 1_000] {
        // The names of the three numbers `spread` gives differ between their two uses.
        let tracks: Vec<PathBuf> = build_library(artists, TRACKS_PER_ARTIST).paths();
        let mut rounds: Vec<[Cost; 5]> = Vec::new();
        let mut prepared: Vec<Cost> = Vec::new();
        let mut shown: Vec<Duration> = Vec::new();
        // One round that is not reported builds what is built once; each later one replaces a list of this size.
        for round in 0..8 {
            let copy: Vec<PathBuf> = tracks.clone();
            // What the thread that reads a folder does before the list is handed over, on a thread of its own as
            // there: names made on the window's thread would share its part of the allocator, and freeing them
            // behind the window's back would slow the steps measured after it.
            let reading = std::thread::spawn(move || {
                let mut queue: Queue = Queue::new();
                queue.set_display_root(Some(PathBuf::from(LIBRARY)));
                let preparing: Cost = cost_of(|| queue.set_tracks(copy));
                return (queue, preparing);
            });
            let (queue, preparing): (Queue, Cost) = reading.join().expect("the list is prepared");
            let updates: [Update; 2] = [
                Update::Library(queue.shared_tracks()),
                Update::Queue(queue.names()),
            ];
            drop(queue);
            let costs: [Cost; 5] = steps_of(&app, &updates);
            if round > 0 {
                shown.push(preparing.time + costs[0].time + costs[1].time);
                prepared.push(preparing);
                rounds.push(costs);
            }
        }
        println!("== {} tracks ==", tracks.len());
        let (typical, shortest, longest) =
            spread(prepared.iter().map(|cost| return cost.time).collect());
        println!(
            "  preparing the list {typical:.3} ms (min {shortest:.3}, max {longest:.3}), {} allocations, {} bytes kept",
            prepared[6].allocations, prepared[6].kept_bytes
        );
        let (usual, quickest, slowest) = spread(shown);
        println!("  prepared and shown {usual:.3} ms (min {quickest:.3}, max {slowest:.3})");
        for (position, step) in STEPS.iter().enumerate() {
            let (median, least, most) = spread(
                rounds
                    .iter()
                    .map(|round| return round[position].time)
                    .collect(),
            );
            println!(
                "  {step:<28} {median:>10.3} ms (min {least:.3}, max {most:.3}), {} allocations",
                rounds[6][position].allocations
            );
        }
    }
}

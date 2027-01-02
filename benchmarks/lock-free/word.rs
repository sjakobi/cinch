use std::sync::atomic::{AtomicU64, Ordering::*};
use std::thread;

unsafe extern "C" {
    fn window_enter(n: i64) -> i64;
    fn window_leave(n: i64, sum: i64) -> i64;
    fn word_config(index: i64) -> i64;
    fn word_report(successes: i64) -> i64;
}

#[inline(never)]
fn measure(cell: &AtomicU64, mode: i64, index: i64, n: i64) -> (i64, i64) {
    let mut wins = 0;
    match mode {
        0 => {
            for _ in 0..n {
                let old = cell.load(Relaxed);
                assert_ne!(old, u64::MAX);
                wins += cell
                    .compare_exchange(old, old + 1, Relaxed, Relaxed)
                    .is_ok() as i64;
            }
        }
        1 => {
            for _ in 0..n {
                let bit = 1u64 << index;
                assert_eq!(cell.fetch_or(bit, Release) & bit, 0);
                wins += i64::from(cell.swap(0, Acquire).count_ones());
            }
        }
        2 => {
            for _ in 0..n {
                let old = cell.load(Relaxed);
                assert_ne!(old, 0);
                if cell
                    .compare_exchange(old, old & (old - 1), Acquire, Relaxed)
                    .is_ok()
                {
                    let bit = 1u64 << old.trailing_zeros();
                    assert_eq!(cell.fetch_or(bit, Release) & bit, 0);
                    wins += 1;
                }
            }
        }
        3 => {
            let mut taken = 0;
            for _ in 0..n {
                wins += cell.compare_exchange(0, 1, Release, Relaxed).is_ok() as i64;
                let payload = cell.swap(0, Acquire);
                assert!(payload <= 1);
                taken += payload as i64;
            }
            return (wins, wins - taken);
        }
        _ => unreachable!(),
    }
    (wins, 0)
}

fn main() {
    let [mode, workers, n, private] = [0, 1, 2, 3].map(|i| unsafe { word_config(i) });
    let initial = if mode == 2 { u64::MAX } else { 0 };
    let shared = AtomicU64::new(initial);
    let worker = |index| {
        let local = AtomicU64::new(initial);
        let cell = std::hint::black_box(if private == 1 { &local } else { &shared });
        unsafe { window_enter(workers) };
        let (wins, balance) = measure(cell, mode, index, n);
        unsafe { window_leave(workers, balance) };
        if mode == 0 && private == 1 {
            assert_eq!(local.load(Relaxed), wins as u64);
        }
        wins
    };
    let wins = if workers == 1 {
        worker(0)
    } else {
        thread::scope(|s| {
            let team: Vec<_> = (0..workers).map(|i| s.spawn(move || worker(i))).collect();
            team.into_iter().map(|t| t.join().unwrap()).sum()
        })
    };
    if mode == 0 && private == 0 {
        assert_eq!(shared.load(Relaxed), wins as u64);
    }
    assert_eq!(unsafe { word_report(wins) }, 0);
}

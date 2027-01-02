use std::sync::atomic::{AtomicI64, Ordering::Relaxed};
use std::thread;

#[cfg(window)]
unsafe extern "C" {
    fn window_enter(workers: i64) -> i64;
    fn window_leave(workers: i64, sum: i64) -> i64;
    fn window_report(expected: i64) -> i64;
}

fn main() {
    let count: i64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let workers: i64 = std::env::args().nth(2).unwrap().parse().unwrap();
    let cell = AtomicI64::new(0);
    let bump = || {
        #[cfg(window)]
        unsafe {
            window_enter(workers);
        }
        #[cfg(returned)]
        let mut sum = 0i64;
        for _ in 0..count {
            #[cfg(returned)]
            {
                sum = sum.wrapping_add(cell.fetch_add(1, Relaxed));
            }
            #[cfg(not(returned))]
            cell.fetch_add(1, Relaxed);
        }
        #[cfg(window)]
        unsafe {
            #[cfg(not(returned))]
            let sum = 0;
            window_leave(workers, sum);
        }
    };
    if workers == 1 {
        bump();
    } else {
        thread::scope(|s| {
            for _ in 0..workers {
                s.spawn(bump);
            }
        });
    }
    let n = count * workers;
    assert_eq!(cell.load(Relaxed), n);
    #[cfg(window)]
    unsafe {
        let expected = if cfg!(returned) {
            (n as i128 * (n - 1) as i128 / 2) as i64
        } else {
            0
        };
        assert_eq!(window_report(expected), 0);
    }
}

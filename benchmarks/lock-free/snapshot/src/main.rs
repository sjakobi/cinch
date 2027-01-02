use arc_swap::ArcSwap;
use std::sync::Arc;
use std::thread;

unsafe extern "C" {
    fn window_enter(n: i64) -> i64;
    fn window_leave(n: i64, sum: i64) -> i64;
    fn word_config(index: i64) -> i64;
    fn window_report(sum: i64) -> i64;
}

fn main() {
    let [writers, workers, n] = [0, 1, 2].map(|i| unsafe { word_config(i) });
    let versions = [Arc::new([0u64; 8]), Arc::new([u64::MAX; 8])];
    let store = ArcSwap::new(versions[0].clone());
    let worker = |role: i64| {
        unsafe { window_enter(workers) };
        if role < writers {
            for i in 0..n {
                store.store(versions[1 - (i as usize & 1)].clone());
            }
        } else {
            for _ in 0..n {
                let snapshot = store.load();
                assert!(**snapshot == [0; 8] || **snapshot == [u64::MAX; 8]);
            }
        }
        unsafe { window_leave(workers, 0) };
    };
    if workers == 1 {
        worker(0)
    } else {
        thread::scope(|s| {
            for i in 0..workers {
                s.spawn(move || worker(i));
            }
        });
    }
    let final_index = if writers == 0 { 0 } else { n as usize & 1 };
    assert_eq!(**store.load(), *versions[final_index]);
    assert_eq!(unsafe { window_report(0) }, 0);
}

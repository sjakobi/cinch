use dashmap::DashMap;
use std::thread;

unsafe extern "C" {
    fn window_enter(n: i64) -> i64;
    fn window_leave(n: i64, sum: i64) -> i64;
    fn word_config(index: i64) -> i64;
    fn window_report(sum: i64) -> i64;
}

fn prepare() -> DashMap<u32, u32> {
    let table = DashMap::with_capacity_and_shard_amount(2048, 16);
    for key in 0..1024 {
        assert!(table.insert(key, key).is_none());
    }
    table
}

fn main() {
    let [workers, count, private] = [1, 2, 3].map(|i| unsafe { word_config(i) });
    let shared = prepare();
    let worker = |index: i64| {
        let local = (private != 0).then(prepare);
        let table = local.as_ref().unwrap_or(&shared);
        let offset = index as u32 * 251;
        unsafe { window_enter(workers) };
        for i in 0..count as u32 {
            let key = i.wrapping_add(offset) & 1023;
            if i & 15 == 0 {
                let old = key | (i & 1024);
                assert_eq!(table.insert(key, old ^ 1024), Some(old));
            } else {
                assert_eq!(*table.get(&key).unwrap() & !1024, key);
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
    assert_eq!(unsafe { window_report(0) }, 0);
}

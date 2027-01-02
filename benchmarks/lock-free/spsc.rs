use rtrb::RingBuffer;
use std::thread;

unsafe extern "C" {
    fn window_enter(n: i64) -> i64;
    fn window_leave(n: i64, sum: i64) -> i64;
    fn word_config(index: i64) -> i64;
    fn window_report(expected: i64) -> i64;
}

fn main() {
    let capacity = unsafe { word_config(0) } as usize;
    let n = unsafe { word_config(2) } as u64;
    let (mut producer, mut consumer) = RingBuffer::new(capacity);
    assert_eq!(producer.slots(), capacity);
    thread::scope(|s| {
        s.spawn(|| {
            unsafe { window_enter(2) };
            for i in 0..n {
                while producer.push(i).is_err() {}
            }
            unsafe { window_leave(2, 0) };
        });
        s.spawn(|| {
            unsafe { window_enter(2) };
            let mut valid = true;
            for i in 0..n {
                loop {
                    if let Ok(item) = consumer.pop() {
                        valid = valid && item == i;
                        break;
                    }
                }
            }
            unsafe { window_leave(2, i64::from(!valid)) };
        });
    });
    assert!(consumer.pop().is_err());
    assert_eq!(unsafe { window_report(0) }, 0);
}

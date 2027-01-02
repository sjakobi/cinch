use crossbeam_deque::{Steal, Stealer, Worker};
use crossbeam_queue::ArrayQueue;
use lockfree::stack::Stack;
use std::thread;

unsafe extern "C" {
    fn window_enter(n: i64) -> i64;
    fn window_leave(n: i64, sum: i64) -> i64;
    fn word_config(index: i64) -> i64;
    fn queue_plan(index: i64, field: i64) -> i64;
    fn window_report(sum: i64) -> i64;
}

struct Shared {
    queue: ArrayQueue<u64>,
    stack: Stack<u64>,
    thief: Stealer<u64>,
    depth: usize,
    workers: i64,
    private: bool,
}

impl Shared {
    fn run(&self, index: i64, owner: Option<Worker<u64>>) {
        let [role, start, count, mut quota] =
            [0, 1, 2, 3].map(|i| unsafe { queue_plan(index, i) } as u64);
        let local = Stack::new();
        let stack = if self.private { &local } else { &self.stack };
        let mut sum = 0u64;
        unsafe { window_enter(self.workers) };
        match role {
            0 => {
                let depth = self.depth as u64;
                for first in (start..start + count).step_by(self.depth) {
                    for ticket in first..first + depth {
                        self.queue.push(ticket).unwrap();
                    }
                    for ticket in first..first + depth {
                        assert_eq!(self.queue.pop(), Some(ticket));
                        sum += ticket;
                    }
                }
            }
            1 => {
                for ticket in start..start + count {
                    while self.queue.push(ticket).is_err() {}
                }
            }
            2 => {
                for _ in 0..count {
                    loop {
                        if let Some(value) = self.queue.pop() {
                            sum += value;
                            break;
                        }
                    }
                }
            }
            3 => {
                for ticket in start..start + count {
                    stack.push(ticket);
                    sum += stack.pop().unwrap();
                }
            }
            4 => {
                let deque = owner.as_ref().unwrap();
                let mut ticket = start;
                while ticket < start + count {
                    let sent = deque.len() < self.depth;
                    if sent {
                        deque.push(ticket);
                    }
                    if quota > 0 && (!sent || ticket & 1 == 0) {
                        if let Some(value) = deque.pop() {
                            sum += value;
                            quota -= 1;
                        }
                    }
                    ticket += sent as u64;
                }
                while quota > 0 {
                    if let Some(value) = deque.pop() {
                        sum += value;
                        quota -= 1;
                    }
                }
            }
            5 => {
                for _ in 0..count {
                    loop {
                        if let Steal::Success(value) = self.thief.steal() {
                            sum += value;
                            break;
                        }
                    }
                }
            }
            _ => unreachable!(),
        }
        unsafe { window_leave(self.workers, sum as i64) };
    }
}

fn main() {
    let [depth, workers, n, private] = [0, 1, 2, 3].map(|i| unsafe { word_config(i) });
    let owner = Worker::new_lifo();
    let shared = Shared {
        queue: ArrayQueue::new(depth as usize),
        stack: Stack::new(),
        thief: owner.stealer(),
        depth: depth as usize,
        workers,
        private: private != 0,
    };
    if workers == 1 {
        shared.run(0, Some(owner))
    } else {
        thread::scope(|s| {
            let team = &shared;
            s.spawn(move || team.run(0, Some(owner)));
            for i in 1..workers {
                s.spawn(move || team.run(i, None));
            }
        });
    }
    let n = n as u64;
    assert_eq!(unsafe { window_report((n * (n + 1) / 2) as i64) }, 0);
}

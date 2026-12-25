# 23. Testing every event in every state

A test usually follows one sequence of events: connect, send, receive, close. Bugs often hide in the sequences nobody thought of, such as an error in the middle of an upload, or a retry after the last try.

`effect/test/explore` finds them by trying every event in every state. You give it a function that takes a state and an event and returns the next state. It begins in one state, goes on from every state it finds, and checks your claims about the states and steps.

Prerequisites: [data and matching](04-data-and-matching.md) and [effects and IO](10-effects-and-io.md).

# A job that is tried three times

A job waits in a queue until it is started. If it fails, it goes back to the queue, but after three tries it is given up.

<!-- cinch:run exit=0 stdout="ok job: 10 states, 9 steps, dead ends: 4\nok job: it is tried at most three times\nok job: it can be given up\nok job: only `Start` counts as a try\nok job: nothing happens once it is over\nok job: a running job can succeed\nok job: there is always a way to end\n7 cases, 7 assertions, 0 failures\n" -->
```cinch
import data/bool
import data/finite (Finite, enumerate)
import data/string (to-bytes)
import effect/test (render-report, report-ok, run-suite)
import effect/test/explore
import relation/eq (Eq, (/=), (==))
import relation/ord ((<), (<=))
import text/show (Show)

data Phase deriving (Eq, Show) | Queued | Running | Done | GivenUp

data Job deriving (Eq, Show) = { phase: Phase, tries: Nat }

data Event deriving (Eq, Show, Finite) | Start | Succeed | Fail

step: Job -> Event -> Option Job
step job event = case (job.phase, event) of
  (Queued, Start) -> Some (Job { phase = Running, tries = job.tries + 1 })
  (Running, Succeed) -> Some (Job { ..job, phase = Done })
  (Running, Fail) -> Some (Job { ..job, phase = if job.tries < 3 then Queued else GivenUp })
  _ -> None

job: StateMachine Job Event
job = StateMachine {
  start = Job { phase = Queued, tries = 0 },
  step,
  events = enumerate (),
  within = anywhere,
}

over: Job -> Bool
over j = j.phase == Done || j.phase == GivenUp

main: [IO] Int
main = do
  report <- run-suite $ explore "job" job [
    every-state "it is tried at most three times" { when = anywhere, holds = (\j -> j.tries <= 3) },
    some-state "it can be given up" (\j -> j.phase == GivenUp),
    every-step "only `Start` counts as a try" {
      when = (\before _ after -> after.tries /= before.tries),
      holds = (\_ event _ -> event == Start),
    },
    must-refuse "nothing happens once it is over" { when = over, events = enumerate () },
    must-accept "a running job can succeed" { when = (\j -> j.phase == Running), events = [Succeed] },
    can-reach "there is always a way to end" { from = anywhere, to = over }
  ]
  _ <- ioWrite (to-bytes (render-report report))
  if report-ok report then 0 else 1
```

A `StateMachine` has four fields. `start` is the state where the search begins. `step` is the function under test, and it returns `None` for an event that it refuses. `events` lists the events to try in every state. Because `Event` derives `Finite`, `enumerate ()` lists all its values. `within` can limit the search, as shown below, and `anywhere` sets no limit.

`explore` takes a name, the machine and a list of claims. It returns test cases for `run-suite`: one for the search and one for each claim. The state type needs `Eq` and `Show`, and the event type needs `Show`, since a failure prints both.

The program prints:

```text
ok job: 10 states, 9 steps, dead ends: 4
ok job: it is tried at most three times
ok job: it can be given up
ok job: only `Start` counts as a try
ok job: nothing happens once it is over
ok job: a running job can succeed
ok job: there is always a way to end
7 cases, 7 assertions, 0 failures
```

The first line tells how much was tried: 10 states, and 9 steps between them. A dead end is a state that no event changes. The four here are the job that was given up and the jobs that were done after one, two and three tries. If some event is refused in every state, the line ends with its name, as in `never accepted: Cancel`.

# When a claim fails

Say somebody writes `job.tries <= 3` instead of `job.tries < 3` in `step`. Now the job is tried four times, and the report shows how:

```text
1) job: it is tried at most three times: false in the last state
  start  Job { phase = Queued, tries = 0 }
  Start  Job { phase = Running, tries = 1 }
  Fail   Job { phase = Queued, tries = 1 }
  Start  Job { phase = Running, tries = 2 }
  Fail   Job { phase = Queued, tries = 2 }
  Start  Job { phase = Running, tries = 3 }
  Fail   Job { phase = Queued, tries = 3 }
  Start  Job { phase = Running, tries = 4 }
```

The first line names the claim and says what is wrong. Below it is the start state, and then each event with the state after it. The claim is false in the last of these states, and no shorter list of events makes it false.

The other claims fail in the same way. For `every-step`, `must-accept` and `must-refuse`, the last line is the step that breaks the claim, and it reads `refused` in place of a state if the event was refused. For `can-reach`, the last state is one with no way to `to`. `some-state` has no state to show, so it only tells how many states were visited.

# What you can claim

| Claim | Holds if |
| --- | --- |
| `every-state "…" { when, holds }` | in every state where `when` is true, `holds` is true |
| `some-state "…" (\state -> …)` | it is true in at least one state |
| `every-step "…" { when, holds }` | for every accepted event where `when` is true, `holds` is true |
| `must-accept "…" { when, events }` | in every state where `when` is true, each of `events` is accepted |
| `must-refuse "…" { when, events }` | in every state where `when` is true, each of `events` is refused |
| `can-reach "…" { from, to }` | from every state where `from` is true, some list of events leads to a state where `to` is true |

The conditions are functions of the state. In `every-step`, `when` and `holds` get the state before, the event and the state after. Where there is no condition, write `anywhere`, or `any-step` in `every-step`.

Three things to keep in mind:

- `every-step` never sees a refused event, so it may still pass when `step` refuses too much. Claim with `must-accept`, `some-state` or `can-reach` what has to be possible.
- If `when` or `from` is never true, the claim fails with "never tested". So write a condition into `when`, not into `holds` as `not a || b`, which also passes if `a` is never true.
- `can-reach` says that there is a way. Whether the program takes it is another matter: the step function doesn't decide if a server ever answers. The way may also lead through an error. "A copying connection can become ready" still holds if the normal end of a copy is refused, because the connection also becomes ready after an error. If one event has to work, claim that with `must-accept`.

# Too many states

If a number in the state can always grow, the search never ends. `within` says where to stop. This is from the test of the Postgres client, and follows a connection as long as it waits for at most two syncs:

```cinch
wire = StateMachine {
  start = conn-init,
  step = step-wire,
  events,
  within = \c -> c.pending-syncs <= 2,
}
```

A step that leads outside is still checked by `every-step`, `must-accept` and `must-refuse`. The state it leads to is not checked by `every-state`, and the search doesn't go on from there. The first line of the output tells how many such steps there were:

```text
ok wire: 257 states, 1100 steps, dead ends: 72, steps not followed: 24
```

`can-reach` only looks for ways through states inside `within`. If some steps were not followed, its failure reads "no way from the last state without leaving `within`", because there may be a way through the states outside.

Start with a small limit. Many mistakes already show up with two open requests, but the test says nothing about the states outside `within`. A search that finds more than 100000 states fails without checking any claim, and asks for a narrower `within`.

# Test what the program runs

A copy of the logic, made for the test, can be right while the program is wrong. So write the part that decides as a pure function, and let both the program and the test call it. This is how the Postgres client works: `postgres/io` reads and writes the socket, and asks `step-wire` in `postgres/kernel` whether a step of the protocol is allowed. `packages/postgres/tests/wire_protocol_test.cinch` explores that same `step-wire`. It found a gap, which is fixed now: PostgreSQL may report an error at any time during `COPY FROM STDIN`, but `step-wire` refused it.

If the function has another shape, adapt it in `step`. The Kafka client knows its events by number, and one of its functions takes an extra `Bool`:

```cinch
data EosEvent deriving (Eq, Show) | EosEvent Event Bool

step = \state (EosEvent (Event _ code) restored) -> eos-step state code restored
```

Such an adapter should only move arguments around. Once it decides anything by looking at the event or the state, the test covers logic that the program doesn't have.

# Other ways to check

- If there are too many states for any useful `within`, `prop-check-machine` in `effect/test/property` tries random runs and shortens the ones that fail.
- If something has to be true for all values, like all 2⁶⁴ states of a packed word, [prove it](24-proving-programs-and-math.md).

# Exercises

**Exercise 1.** Add an event `Cancel` that moves a queued or running job to `GivenUp`. Which claim fails if you forget to handle it in a running job, and which one would you add?

<details><summary>Answer</summary>

None fails: `step` refuses `Cancel` there, and no claim says that it shouldn't. Add one:

```cinch
must-accept "a job can be cancelled until it is over" { when = (\j -> not (over j)), events = [Cancel] }
```

</details>

**Exercise 2.** Why is `can-reach "there is always a way to end" { from = anywhere, to = over }` stronger than the claim that every state which isn't over accepts some event?

<details><summary>Answer</summary>

Two states could lead to each other forever. Each of them accepts an event, but there is no way out.

</details>

Next: [prove programs and mathematics](24-proving-programs-and-math.md).

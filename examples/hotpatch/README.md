# Hotpatching & Live Migration Examples

Four runnable examples demonstrating Cinch's end-to-end hotpatching, linear state
migration, compile-time contract checking, and live rollback workflow
(`#[hotpatch]`, `instance Upgrade`, `effect/evolution`, and `cinch hotpatch`).

| Example | What it demonstrates |
| --- | --- |
| [`01-counter-live-migration/`](01-counter-live-migration/) | Full V1 (`StateV1 { value }`) -> V2 (`StateV2 { base, delta }`) linear migration (`%1`), `cinch hotpatch inspect/verify/bundle`, live `dlopen` reload, and live rollback to V1 with zero lost state |
| [`02-pricing-rules-engine/`](02-pricing-rules-engine/) | Live checkout pricing service upgrading from flat sales tax (V1) to tiered loyalty + tax (V2), plus an intentionally broken V3 schema (`rev3_broken/Pricing.cinch`) rejected at compile time for dropping `tax-bps` without a migration |
| [`03-protocol-state-machine/`](03-protocol-state-machine/) | Upgrades an unbatched protocol router to a windowed one with `#[hotpatch]` and `instance Upgrade`, and checks that flow control (`in-flight <= window`) holds across the migration |
| [`04-audio-dsp-synth/`](04-audio-dsp-synth/) | Fixed-point procedural audio synthesizer hot-swapping from a single oscillator (V1) to a dual-detuned oscillator + 1-pole lowpass filter (V2) while migrating oscillator phase live with zero-click (`delta = 0`) continuity |

## Run all examples

```bash
./examples/hotpatch/verify_all.sh
```

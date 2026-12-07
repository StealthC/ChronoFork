# Session State — 2026-11-27

**Date:** 2026-11-27

## Current Position

- **Milestone:** M8 — Functional Mega Drive emulator (**active**; M8 stays open and its
  Definition of Done is not amended — owner decision O-2, 2026-11-20).
- **Phase 8.4 — Z80, bus arbitration and audio: complete, verified, reviewed and merged.**
  PR #31 (`Closes #17`) merged into `main` at `dc5b319`; payload/state/config v6.
- **W1 — boot/bus/DMA hardening: complete.** PR #33 (`994c3f2`) added the 24-bit bus
  choke point, RAM mirror, the `0xA10008–0xA1000F` control window, typed rejection of
  68000-memory DMA, the boot-gate harness and the re-verified 8.4 suite (the affected test
  goldens moved with the changed semantics). **G-BOOT-0 and
  G-BOOT-1 PASS at the W1 freeze** — both commercial fixtures complete the full step
  budget with no host error and every bootstrap marker holds; the result and its marker
  semantics are recorded in the committed
  [`boot_gate.rs`](../../crates/chronofork-megadrive/tests/boot_gate.rs) header, and the
  measured per-revision profile stays in the ignored `.research/w1-2026-11-21/` evidence.
  Follow-on landings: W1.8 payload bound (#38, `e6138b6`), VDP `0x0C` 8-bit VRAM read and
  payload v8 (#39, `a9fe4ae`, [ADR-0017](../adr/0017-vdp-read-cache-and-payload-v8.md)),
  hygiene/provenance (#40, `4993328`) and one global YM2612 selector with payload v9
  (#41, `1390841`, [ADR-0018](../adr/0018-ym2612-global-selector-and-payload-v9.md)).
  **There is no open W1.6/W1.7 work.**
- **W2 — execution/verification contract: W2.1–W2.4 + the single-wire contract INTEGRATED;
  W2.5b/W2.5c (Arc payload, scratch, lazy scratch) reviewed and published for integration on
  `agent/w2-5-2026-11-28` (PR #44, **not merged**); W2.7 report published; W2.8 under
  independent review; W2.6 (optional) is not started; W2 is not complete.**
  PR #42 merged W2.1/W2.2 into `main` at `cbba190` (post-merge CI `46079267918` success).
  The W2.3a–c/W2.4a–b checkpoint and the single-wire simplification (commit `e94654e`) were
  merged through **PR #43** at `70ac7fe5b4dfa358653caeabf07671a40e4956fb` (`70ac7fe`; owner
  merge on 2026-11-28), and the post-merge CI run **`46200534660`** (`headSha 70ac7fe`,
  workflow `CI`) **succeeded** (completed 2026-11-28T23:15:26Z).
  Plan W2.1 = design W2-1 (`Backend::state_hash` required with no default, `step_verified`
  routes through the single hash source, `StepOutcome` is digest-free with `verified`); plan
  W2.2 = design W2-2 (`step` does not hash; digest consumers use the verified path).
  W2.3a–c added the target `StepOutcome` shape, the single batch primitive/`run_until`/
  `run_cycles`, the typed stop grammar, lock-free `CancelToken`/`RunControl` cancellation and
  the absolute host deadline. W2.4a added the cheap `status()`/`inspection` split. The
  parallel v1/v2 wire was then collapsed to **one ChronoFork API contract** (the former v2
  shape): `ApiVersion`, `version.rs`, the v1 projection, versioned dispatch/error envelopes,
  the `X-ChronoFork-API` header/`requested_version` refusal, the client probe/selector and
  the MCP `_meta` selector were removed, leaving one `dispatch`, one result shape and one
  error envelope. Review trail: `t18` verification; `t19`/`t22`/`t23`/`t24`/`t25` for
  W2.3/W2.4 (`t19`/`t23` NEEDS_REVISION, `t25` final PASS); `t26`/`t27`/`t29`/`t30` for the
  single wire (`t27` NEEDS_REVISION, `t30` final PASS).
  **W2.5b** (narrow scope per the t32 baseline; design W2-5b) makes
  `BackendSnapshot.payload` an `Arc<Vec<u8>>` with value equality: snapshot/checkpoint
  **record clones** share the payload allocation (a fork still restores the payload, produces
  a fresh child initial snapshot and serializes the record in `adopt_snapshot` to measure
  length). The Mega Drive serializer writes the state body/framing into a reused per-machine
  scratch buffer and hashes the `STATE_MAGIC`-prefixed bytes in place, so verified hashing and
  snapshot capture do not allocate a second framing buffer; serialized payload/checkpoint
  bytes and goldens are unchanged. `Arc<BackendSnapshot>` initial_state is deferred (a shared
  payload already makes its clone an `Arc` bump) and `reap()` is deferred to W3.3 (the t32
  baseline found no W2.5 performance win). Review trail: `t32` baseline, `t33` implementation,
  `t34` final PASS (two low docs findings L1/L2 fixed before publication); the net effect is a
  **W2.7** measurement.
  **W2.5c** makes that scratch **lazy** (allocated on the first hash/snapshot), removing the
  W2.5b machine-create cost: machine-create 2.62–2.68 µs vs 2.75 µs base, while the
  hash/verified/snapshot gains (2.5–2.8×) are retained. Independent review `t40` PASS; the
  residual session-create/status/inspect/one-step-service cost (1.22–1.50×) is reproduced but
  a no-scratch probe removes the scratch together with the W2.5b serializer refactor and
  cannot isolate a single cause (**Arc/layout or codegen/measurement**), so the durable docs
  keep that hedge. The t44 follow-up fixed the `scratch_buffer` rustdoc (comment-only, no
  behavior change) and is included in the publication commit. Durable summary:
  [docs/reviews/2026-11-28-w2-5c/REPORT.md](../reviews/2026-11-28-w2-5c/REPORT.md).
  **W2.7 report published**: G1–G6 methodology, interleaved A/B, p50/p95, minor faults,
  allocator mode and the verified path measured on the W2.5b tree vs `70ac7fe`; the
  `AppService::run` one-step chunk is **52×** slower per step than the bulk primitive
  (8.42 µs vs 0.162 µs/passo) and remains an explicit pending item with options A–D; **no
  G-PERF gate pass and no FPS/game claim** (shared host, not a calibrated runner); the
  historical ~3.65M steps/s is labelled backend digest-free step throughput, not end-to-end.
  Report: [docs/reviews/2026-11-28-w2-7-gperf/REPORT.md](../reviews/2026-11-28-w2-7-gperf/REPORT.md).
  **W2.8** (movie policy) is under independent review and is not part of PR #44.
  **Persistent policy:** ChronoFork has **no public API stability policy yet**; the single
  contract is the only ChronoFork wire; MCP stays `2025-03-26` with `_meta` accepted for
  non-version metadata; schema identifiers and persisted formats are preserved. Durable
  summaries:
  [docs/reviews/2026-11-27-w2-checkpoint/REPORT.md](../reviews/2026-11-27-w2-checkpoint/REPORT.md),
  [docs/reviews/2026-11-28-w2-3-4-checkpoint/REPORT.md](../reviews/2026-11-28-w2-3-4-checkpoint/REPORT.md),
  [docs/reviews/2026-11-28-w2-5b/REPORT.md](../reviews/2026-11-28-w2-5b/REPORT.md),
  [docs/reviews/2026-11-28-w2-5c/REPORT.md](../reviews/2026-11-28-w2-5c/REPORT.md) and
  [docs/reviews/2026-11-28-w2-7-gperf/REPORT.md](../reviews/2026-11-28-w2-7-gperf/REPORT.md)
  (raw evidence in ignored `.research/consolidation-w2-2026-11-27/`).
  **Remaining work:** **W2.5b is published and awaiting integration**; **W2.7** (G-PERF) and
  **W2.8** (movie policy) are the next blocks; **W2.6** (optional render) is not started.
  `AppService::run` still composes **one-step batches** to publish the exact failed prefix and
  remains an explicit pending item until its cost/alternatives are evaluated. **W2.7 must
  measure session/service overhead, not just backend steps**: the historical ~3.65M steps/s
  figure is backend-step throughput, not end-to-end performance. Governing ADR:
  [ADR-0015](../adr/0015-verification-contract.md). Detail:
  [plan §4 W2 and its execution ledger](../superpowers/plans/2026-11-20-consolidation-and-agent-api.md#12-execution-ledger-2026-11-27)
  and the [W2 design](../superpowers/specs/2026-11-20-w2-verification-migration-design.md).
- **W3 — service/concurrency/agent API: partial.** W3.1–W3.3 landed in PR #35
  (`a295834`): per-session owner, registry and the phased lock protocol; lock-free
  cancel/deadline plus expected revision and the bounded operation journal; quotas,
  `close`/`reap` semantics and the bounded closed-entry set. Executable coverage:
  `crates/chronofork-service/tests/w3_{concurrency,control,lifecycle}.rs`. **Evidence
  gap:** the W3.1 250 ms p95 `list`/`cancel` target is not yet measured by an executable
  test (barrier overlap, no-deadlock and atomic-admission tests exist; latency is not
  captured). W3.4 (composed API + limits table), W3.4a (frame capture) and W3.5 (live
  session save/load) are pending.
- **W4 — quality and reproducible evidence: partial.** PR #35 added committed synthetic
  fixtures with `fixture_integrity` (W4.1), the pinned differential with an explicit
  skip/exit matrix and `oracle_harness` (W4.2), the exception/`TRAP`/`RTE` synthetic ROM
  (W4.3), the fixture-required and cross-profile demo-golden guards (W4.5) and the CI
  layers in `.github/workflows/ci.yml` (W4.7). W4.8 is partial: dated gate evidence was
  separated and re-homed by #40. W4.4 (mutation control) and W4.6 (frozen KidEngine
  script) are pending.
- **W5 — backend and product consolidation: pending.** W5.1 is satisfied by the 8.4
  merge (`dc5b319`); W5.2–W5.6 (8.5 timers/controllers, audio verification, 8.6a
  compatibility, performance, 8.6c) are pending.
- **Deferred (not scheduled):** 8.7 execution modes/capture, 8.8 native window, M9, and
  the post-M8 MCP migration. M8 remains open for them.
- **Security posture:** the non-loopback bind refusal is **implemented** (owner decision
  2026-11-20; [ADR-0014](../adr/0014-v1-scope-single-user-loopback.md) §1/G-SEC). The CLI
  refuses at argument parsing, before the token file is read, the service is composed or a
  socket is bound, and `chronofork_transport::serve` refuses before `TcpListener::bind`;
  `crates/chronofork-cli/tests/serve_bind.rs` and
  `crates/chronofork-transport/tests/http.rs` prove it. This fix is outside the
  W2.1/W2.2 checkpoint. The dated M6 acceptance record
  (`docs/quality/m6-agent-interfaces-acceptance.md`) still describes the old
  accept-and-warn baseline; it is historical evidence superseded by ADR-0014's
  2026-11-27 implementation status.

## Open Decisions

- W2.1–W2.4 and the **single ChronoFork API contract** are integrated at `70ac7fe` (PR #43);
  there is no public API stability policy (the former v1/v2 selector is historical ADR
  context only). **W2.5b/W2.5c are implemented, independently reviewed (t34/t40 PASS) and
  published for integration on `agent/w2-5-2026-11-28` (PR #44, not merged); the W2.7 report
  is published; W2.8 is under independent review; W2.6 (optional) is not started**; W2 is not
  complete until they land. `AppService::run`'s one-step batching remains an explicit pending
  item with the W2.7 evidence (52× vs the bulk primitive; options A–D), and W2.7 measures
  session/service overhead rather than backend steps alone.
- The W3.1 p95 latency target needs a measured test on a calibrated runner before W3.1
  can be called closed; the scale and no-deadlock behaviour is already covered.
- Phase 8.5 must have its plan's port-3 rule corrected before execution (plan W5.2
  carry-over from the W1 review).

## Blockers

- **None.** W2.1–W2.4 and the single-wire contract are integrated at `70ac7fe` (PR #43) with
  the post-merge CI run `46200534660` green. W2.5b/W2.5c are implemented, independently
  reviewed (`t34`/`t40` PASS) and published on `agent/w2-5-2026-11-28` (PR #44) for
  integration; the W2.7 report is published; W2.8 is under independent review; W2.6 is
  optional and not started.
- **Tracked, not blocking:** W3.4/W3.4a/W3.5 and W5 remain pending as recorded below;
  W3.1's p95 measurement waits on a calibrated runner. `AppService::run` one-step batching
  awaits a cost/alternatives evaluation (it is not end-to-end performance).

## Evidence

- Durable W2 checkpoint summaries:
  [docs/reviews/2026-11-27-w2-checkpoint/REPORT.md](../reviews/2026-11-27-w2-checkpoint/REPORT.md)
  (W2.1/W2.2, merged at `cbba190`),
  [docs/reviews/2026-11-28-w2-3-4-checkpoint/REPORT.md](../reviews/2026-11-28-w2-3-4-checkpoint/REPORT.md)
  (W2.3/W2.4 + single wire, integrated at `70ac7fe`),
  [docs/reviews/2026-11-28-w2-5b/REPORT.md](../reviews/2026-11-28-w2-5b/REPORT.md) and
  [docs/reviews/2026-11-28-w2-5c/REPORT.md](../reviews/2026-11-28-w2-5c/REPORT.md)
  (published on PR #44), and
  [docs/reviews/2026-11-28-w2-7-gperf/REPORT.md](../reviews/2026-11-28-w2-7-gperf/REPORT.md)
  (W2.7, no G-PERF pass); the full checkpoint reports and raw logs stay in the ignored
  `.research/consolidation-w2-2026-11-27/` evidence tree.
- Quality gates and their historical records:
  [quality-gates.md](../quality/quality-gates.md); behaviour-preservation evidence:
  [anti-slop refactor evidence](../quality/anti-slop-refactor-evidence.md).
- Execution ledger (W0–W5 status, PR/commit/evidence, next step) and the W2 landing-order
  reconciliation:
  [consolidation plan §12](../superpowers/plans/2026-11-20-consolidation-and-agent-api.md#12-execution-ledger-2026-11-27).
- Accepted decisions: ADRs
  [0014](../adr/0014-v1-scope-single-user-loopback.md),
  [0015](../adr/0015-verification-contract.md),
  [0016](../adr/0016-session-service-and-agent-api.md),
  [0017](../adr/0017-vdp-read-cache-and-payload-v8.md),
  [0018](../adr/0018-ym2612-global-selector-and-payload-v9.md).
- Capability scope and integration evidence stay in the
  [canonical milestone page](../roadmap/milestones.md); this handoff does not restate
  volatile test counts.

## Recommended Next Step

Integrate/evaluate the published **W2.5b/W2.5c** branch `agent/w2-5-2026-11-28` (PR #44,
not merged; `BackendSnapshot.payload` Arc, lazy per-machine scratch, independent reviews
`t34`/`t40` PASS), with the **W2.7 report** already published and the one-step
`AppService::run` pending with its options A–D. Complete the independent review of **W2.8**
(movie policy) — it is not part of PR #44 — and treat **W2.6** (optional render) as not
started. **W2 is not complete** and no merge/stability/G-PERF claim may be made. There is no
public API stability policy. Do not start 8.5. In parallel, close the W3.1 p95 evidence gap
and continue with W3.4 → W3.4a/W3.5. Keep 8.7/8.8/M9 deferred and M8 open, per O-2.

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
  W2.5b/W2.5c and the W2.7 G1–G6 report INTEGRATED at `2c9e9c7` (PR #44); W2.8 movie policy
  INTEGRATED at `1941dae` (PR #45; t36 PASS + t42/t47/t49 fixes); W2.6 (optional) is not
  started; W2 is not complete.**
  PR #42 merged W2.1/W2.2 at `cbba190` (post-merge CI `46079267918` success). The W2.3a–c/
  W2.4a–b checkpoint and the single-wire simplification (`e94654e`) were merged through
  **PR #43** at `70ac7fe5b4dfa358653caeabf07671a40e4956fb` (owner merge 2026-11-28; post-merge
  CI `46200534660` success). **PR #44** merged W2.5b/W2.5c and the W2.7 evidence at
  `2c9e9c73d2220328d5952aedf09fe86f6c5046c0`: `BackendSnapshot.payload` is an
  `Arc<Vec<u8>>` (record-clone sharing, value equality), the Mega Drive scratch is lazy
  (allocated on first hash/snapshot; machine creation at baseline, hash/snapshot gains
  retained; residual session-create/status/inspect cost confounded and recorded without a
  single-cause attribution), `Arc<BackendSnapshot>` initial_state and `reap()` remain
  deferred (W3.3 for `reap`). The W2.7 report records the G1–G6 evidence, the one-step
  `AppService::run` chunk at 52× the bulk primitive with options A–D, **no G-PERF/FPS claim**
  (shared host, not calibrated), and that the historical ~3.65M steps/s is backend-step
  throughput only. **W2.8** (movie v3 `CFMOVIE3` = v2 body + explicit EveryStep policy tag;
  v1 3369/`b6b23b82…` and v2 2412/`04964202…` bytes/replay preserved; unsupported
  policy/format rejected without fallback; 2,000,000-step record cap; CLI
  `tas record --verification-policy every-step`, default legacy v1/v2) is independently
  reviewed (t36 PASS) with t42/t47/t49 fixes and integrated at
  **`1941dae83b4e4495ac9360066434c2e454bef508`** (PR #45; post-merge CI **`47898502815`**
  success); durable summary
  [docs/reviews/2026-11-28-w2-8/REPORT.md](../reviews/2026-11-28-w2-8/REPORT.md).
  **W2.6 (optional render) is not started; W2 is not complete.** There is no public API
  stability policy; MCP stays `2025-03-26` with `_meta` accepted for non-version metadata;
  schema identifiers and persisted formats are preserved. Governing ADR:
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
  W2.5b/W2.5c + the W2.7 report are integrated at `2c9e9c7` (PR #44); **W2.8 movie policy is
  integrated at `1941dae`** (PR #45; t36 PASS + t42/t47/t49 fixes); **W2.6 (optional) is not
  started; W2 is not complete.**
  There is no public API stability policy (the former v1/v2 selector is historical ADR
  context only). `AppService::run`'s one-step batching remains an explicit pending item with
  the W2.7 evidence (52× vs the bulk primitive; options A–D); no G-PERF/FPS claim.
- The W3.1 p95 latency target needs a measured test on a calibrated runner before W3.1
  can be called closed; the scale and no-deadlock behaviour is already covered.
- Phase 8.5 must have its plan's port-3 rule corrected before execution (plan W5.2
  carry-over from the W1 review).

## Blockers

- **None.** W2.1–W2.4 and the single-wire contract are integrated at `70ac7fe` (PR #43) with
  the post-merge CI run `46200534660` green; W2.5b/W2.5c and the W2.7 report are integrated
  at `2c9e9c7` (PR #44); W2.8 movie policy is integrated at `1941dae` (PR #45, post-merge CI
  `47898502815` success); W2.6 is optional and not started.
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
  (integrated at `2c9e9c7`),
  [docs/reviews/2026-11-28-w2-7-gperf/REPORT.md](../reviews/2026-11-28-w2-7-gperf/REPORT.md)
  (W2.7, integrated at `2c9e9c7`, no G-PERF pass), and
  [docs/reviews/2026-11-28-w2-8/REPORT.md](../reviews/2026-11-28-w2-8/REPORT.md) (W2.8,
  integrated at `1941dae`); the full checkpoint reports and raw logs stay in the ignored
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

W2.5b/W2.5c/W2.7 are integrated at `2c9e9c7` and **W2.8 is integrated at `1941dae`** (PR #45,
post-merge CI `47898502815`); evaluate the **service batching B/C proposal**
(`docs/superpowers/specs/2026-12-07-service-batch-and-failed-prefix-proposal.md`) — it is
analysis only and does not authorize implementation. The one-step `AppService::run` remains
pending with the W2.7 options A–D and **W2.6** (optional render) is not started. **W2 is not complete** and no
merge/stability/G-PERF/FPS claim may be made. There is no public API stability policy. Do not
start 8.5. In parallel, close the W3.1 p95 evidence gap and continue with W3.4 →
W3.4a/W3.5. Keep 8.7/8.8/M9 deferred and M8 open, per O-2.

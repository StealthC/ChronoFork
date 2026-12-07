# Proposal — Service batches and the exact failed prefix (B/C)

- **Status:** proposed for owner evaluation; **does not authorize implementation**.
- **Date:** 2026-12-07 (America/Fortaleza).
- **Basis:** W2.7 G1–G6 report (`docs/reviews/2026-11-28-w2-7-gperf/REPORT.md`,
  integrated at `1941dae`) and the current one-step `AppService::run` loop
  (`crates/chronofork-service/src/service.rs`) over
  `Session::run_until`/`Backend::run_batch`.
- **Scope of this document:** analysis and a phased recommendation only. No product code,
  no W2.6/W2.5b work, no API compatibility layer, no claim that W2 or G-PERF is complete.
- **Update (t53):** the C1 failure contract was revised after probing step/batch error
  atomicity; see `.research/consolidation-w2-2026-11-27/w2-c1/REPORT.md` (counterexample,
  Mega Drive error classification, alternatives, tests).

## 1. Current behavior and cost

W2.7 measured, on the fixed `interrupt_rom(3)` NTSC workload, release, interleaved A/B:
`session.run` with one-step batches costs **8.42 µs/step (119 237 steps/s)**, while the
bulk `run_until` primitive costs **0.162 µs/step (6.11M steps/s)** — **52×** difference. The
fixed per-request dispatch (`capabilities`) is ~10.7 µs; `run_until(1 step)` alone is 7.6 µs
and `status()` alone ~7.0 µs. The hashing/verification path is not the cause: the service
requests `VerificationPolicy::None`, and a batch of 1 000 steps amortizes the same work.

The service deliberately runs **one-step batches** so that a failed run publishes exactly the
prefix it applied. The current loop in `AppService::run`:

1. reads the first batch through `Session::run_until(..., 1, ...)`;
2. on success adds that one step's `performed/cycles`, observes the boundary and calls
   `status()`/`state_hash()` once at the end for the response;
3. on a backend failure after earlier steps were applied, retains `step_error`, publishes the
   prefix/revision, then returns the typed error;
4. on cancel/deadline/halt stops at the batch boundary.

The per-batch `status()` inside `run_batch_default` (needed for canonical tick/halt) and the
batch framing dominate every one-step request; the 52× ratio is a service-loop property, not
a backend throughput claim.

## 2. Exact failed-prefix requirement

The service contract (ADR-0016 §2/K3) is that a failed run publishes **exactly the steps it
applied** and advances the revision once, so a caller can reconcile, retry with a known
request key, or pin `expected_revision`. The primitive returns
`Result<BatchOutcome, BackendError>`:

- a successful batch carries `performed`, `cycles`, `tick`, `halted` and the stop reason;
- a **step/backend error carries no `performed`/`cycles`/`tick`**, so the caller cannot know
  how many earlier steps of that batch were applied;
- cancellation and the deadline are **not** errors: they return `Ok(BatchOutcome)` with the
  applied prefix and a stop reason, preserving the prefix.

Because the error case loses progress, the service currently caps every batch at one step.
That is correct but pays the full per-batch cost per step. Any larger batch is acceptable
only if the failed batch can report its applied prefix with the same fidelity.

## 3. Options

### B — remove the per-batch `status()` cost

The batch loop calls `Backend::status()` once at entry to obtain canonical tick/halt. In the
one-step service loop that is one `status()` per step (~7 µs). B supplies the boundary from
the previous outcome instead:

- **B1 (contained):** add an explicit `BatchStart { tick, halted }` argument (or an
  `Option<BatchStart>`) to `Backend::run_batch`/`Session::run_until`; the service passes the
  previous step's `tick`/`halted` and uses `status()` only for the first batch of a run.
  The batch loop keeps the same precedence and canonical values, and the start hint is
  validated/rejected if it contradicts the first observed step where cheaply possible.
- **B2 (avoid a public parameter):** an internal `run_batch_from(start)` used only by the
  session/service path, with the existing `run_batch` delegating with `start = None`. This
  keeps the public surface but duplicates the entry point; the single-primitive rule argues
  against a second loop.
- **B3:** cache the last tick/halt inside the backend. **Rejected**: hidden mutable state,
  stale after restore/import, and the `Backend` trait is `&mut self` but the cache lifetime
  semantics are unclear.

**Effect:** removes most of the ~7 µs `status()`/batch; the remaining 0.16 µs step and fixed
request dispatch still bound the loop, so the likely gain is up to ~2× (8.4 → ~3–4 µs/step),
not 52×. **Cost:** a Rust API change (0.x breaking is allowed but not free), every
`run_batch` caller/test updated, and a new invariant ("the hint must be the canonical prior
boundary"). It does not change the wire JSON, serialized bytes, determinism or TAS/replay.

### C — larger batches with applied progress on error

Use a chunk `k` (e.g. 1 000) of `run_until(k)` and publish the prefix on failure by giving
the error path the progress it already knows internally. **The C1 investigation (t53) found
that `Err` does not mean "no state change":** the synthetic `fetch_u8` advances `pc` before
returning `InvalidConfiguration`, and several Mega Drive paths mutate before a later error.
C1 therefore carries an **exactness/state-integrity marker**, not just `performed`:

- **C1a (recommended shape):** change the primitive result to
  `Result<BatchOutcome, BatchFailure>`, with
  `BatchFailure { error: BackendError, progress: BatchProgress, integrity: FailureIntegrity }`
  and `BatchProgress { performed, cycles, tick, halted }`. `performed` is the number of
  **successfully completed** steps; the failing step is not in the prefix.
  `FailureIntegrity` is:
  - `Recoverable` — the failing step made **no canonical change** (validated/fetched before
    any mutation, or the error is before the step); `performed` is exact and retry is safe;
  - `Indeterminate` — the failing step may have mutated state; `performed` is the completed
    prefix but the tail is not known clean. The service must publish the prefix, mark the
    session indeterminate (or restore a pre-batch checkpoint) and return a typed
    `indeterminate` error; it must not silently continue;
  - `AfterCompleted` — the canonical step completed and the error is in derived/media work;
    treat the step as performed plus a typed media/digest error.
  A backend that cannot prove atomicity reports `Indeterminate`, never `Recoverable`.
- **C1b (optional hardening):** make `step`/`step_verified` themselves return a
  `StepFailure` with the same marker, and/or add exceptional `During` snapshot/restore
  (≈206 KB, ~118/137 µs, only on failure) to turn `Indeterminate` into `Recoverable`. This is
  a separate hardening decision; do not assume `Err=rollback`.
- **C2:** a progress callback passed into the batch (`FnMut(BatchProgress)`). Rejected for
  now: callback lifetime/threading complexity, no need for intermediate reporting, and the
  error already has the final prefix.
- **C3:** larger batches without error progress/integrity. Rejected: loses exact prefix
  (option D in W2.7) and cannot be made compatible with the service contract.

**Effect:** the loop amortizes batch framing/status over `k` steps → near the bulk
0.162 µs/step (up to ~50×); the fixed request dispatch remains unchanged. **Cost:** a real
error-contract change across `backend-api` (all error-returning step sites), `sessions`
(`SessionError` mapping), `service` (prefix publication/revision), and tests. It does not
change the success-shape `BatchOutcome`, JSON response fields, hashes, or the
`performed` semantics on success.

## 4. Risk and test impact

| Area | B | C |
|---|---|---|
| Public Rust API | medium (new start argument/entry point) | medium-high (error type) |
| Wire JSON | none | none (same fields; error envelope unchanged) |
| Exact prefix | unchanged | must test failing step at k, zero-step failure, cancel/deadline/halt |
| Determinism/TAS/replay | unchanged (session/backends) | unchanged; TAS uses `step_verified`, not batches |
| Stop/cancel | unchanged; hint is prior boundary | unchanged; stop reason precedence preserved |
| Tests | all `run_batch` call sites; add hint-invariant test | batch error progress, service prefix/revision, retry/idempotency |

The API-stability policy does not exist (ADR-0015 explicitly says so), so a deliberate
breaking Rust change is allowed, but it should be an owner decision, not an incidental one.

## 5. Phased recommendation

1. **Decide the C1a failure contract first** (`BatchFailure` + `BatchProgress` +
   `FailureIntegrity` before any C implementation). It is the change that actually removes
   the 52× service overhead; B alone only removes the `status()` part. If the owner approves
   the three-way semantics, implement C after a focused design review and keep one batch
   primitive. Do not implement C as "carry performed only"; the t53 counterexample shows that
   is unsound.
2. **If near-term service latency matters before C, do B1 as a contained bridge**, measured
   against the W2.7 harness; do not build B2's duplicate loop merely to avoid the API change.
3. **Do not do C3/D.** Never trade the exact failed prefix for throughput.
4. **Keep W2.6 optional and W2 incomplete**; none of this is a G-PERF/FPS claim or a public
   stability promise.

## 6. Verification plan (when implemented)

- Bench with the W2.7 harness: paired A/B, fixed workload, p50/p95, allocations/faults; report
  service one-step/chunk, bulk `run_until`, fixed dispatch; no absolute FPS promise.
- Unit: failing step at k (0 < k < chunk) yields exactly k applied when `Recoverable`;
  `Indeterminate` reports k plus the marker and no false "clean state" claim; zero-step
  failure yields no revision bump; cancel/deadline/halt still return the same prefix and
  precedence. Construct the synthetic `fetch_u8` counterexample and Mega Drive mid-frame/
  after-step cases.
- Service: response `performed` equals the published prefix; `Recoverable` retry is safe;
  `Indeterminate` marks the session/revision and requires restore before retry; known request
  key does not double-apply; error envelope unchanged except the explicit integrity marker.
- Regression: determinism/twin machines, TAS/replay/player, snapshot/payload bytes and all
  existing service tests; `scripts/check.sh`.
- API docs: ADR-0015/0016 amendments for the chosen contract; no wire version bump.

## 7. Non-goals / authorization

No implementation is proposed by this document. B/C require separate owner approval and a
task with product/test scope. W2.5b/W2.6/W2.7 work, W2-complete, G-PERF and public API
stability are explicitly out of scope; the historical ~3.65M steps/s remains backend-step
throughput only, not end-to-end.

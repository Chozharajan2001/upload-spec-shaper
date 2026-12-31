# Technical Requirements — Upload Spec Shaper

> **Stage 1 · PLAN** · Parent: [intent.md](intent.md) · Status: ✅ Direction approved Stage 1 (Step 1.7) · Completed Stage 2 (2027-01-01)
> Lifecycle: Started Stage 1 (Plan) · Completed Stage 2 (Design — D7 language locked, caps/formats fixed in spec.md)
> Constraints the design (`spec.md`) must satisfy. Decisions marked ⏳ are
> gated on **D7 (single language)** — see intent.md §7.

## TR-1 Safety & privacy (highest priority)

| ID | Requirement |
|---|---|
| TR-1.1 | No network I/O in v1 core at all — no sockets, no telemetry, no update checks |
| TR-1.2 | **No AI model in v1.** Any future model adapter: requirement-text-only input, never file bytes/filename/metadata; output treated as untrusted (see intent.md §4.2) |
| TR-1.3 | Decode limits enforced (max input bytes / max pixels — exact caps in `spec.md`) to stop decompression bombs |
| TR-1.4 | Malformed/truncated/hostile files → clean rejection. No panic/crash path on untrusted input |
| TR-1.5 | Atomic-ish output: write to temp/new file, verify, then present; a failed run leaves no partial output and never touches the original |
| TR-1.6 | No external binaries invoked by the app; no shelling out |

## TR-2 Single-language rule (from intent D4)

- 100% of code in **one** language; deps only from that language's ecosystem, **version-pinned**.
- ⏳ **D7 gate — candidate stacks:**
  - **Rust** (+ GPUI desktop, Phase 2): mature Windows toolchain; `image` crate (PNG/JPEG/WebP…), pure-Rust HEIC crates exist; PDF crates exist. GPUI pre-1.0 → pin revision.
  - **Pure Blood** (+ Blood `ui`): unique/showcase value; but pre-alpha, no backward-compat guarantee, Windows experimental, `pkg/image` has no HEIC/PDF.
- Gate method (Stage 2 start, time-boxed): hello-probe per candidate — install on this Windows machine, decode→resize→re-encode an image, run its tests. Score against: Windows stability · format coverage · PDF/HEIC path · UI/visuals · build time · learning goal. Result recorded in `spec.md`; **D7 must close before `agent.md`.**

## TR-3 Correctness

| ID | Requirement |
|---|---|
| TR-3.1 | Same input + same spec → same output (deterministic encode settings) |
| TR-3.2 | Byte-target search is bounded and always terminates (quality/dimension steps are finite) |
| TR-3.3 | Verification re-opens produced bytes independently of the transform path |
| TR-3.4 | Constraint model rejects impossible/contradictory specs with a plain reason (detail in `spec.md`) |

## TR-4 Compatibility & performance (intent-level)

- Primary platform: **Windows** (developer's machine); macOS/Linux are stretch via the same codebase — no platform-specific forks in MVP.
- Typical phone photo → compliant output in a few seconds (exact budget in `spec.md`).
- No admin rights, no global installs required to run the built tool (see deployment plan).

## TR-5 Quality gates (pointers — built in Stage 4)

- Fixture corpus (20+ real requirement texts) + property test: *success ⇒ always compliant*
- Malformed-input safety test set · format/lint/test hooks via the chosen toolchain only
- `spec.md` maps every FR/TR here to acceptance criteria + evals

## Open questions

- Exact decode caps, performance budget, output-naming — all `spec.md`.
- If Rust: GPUI pinned by git rev or versioned crate? If Blood: compiler pin in `package.blood`.



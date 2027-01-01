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
- ✅ **D7 LOCKED — Rust (Stage 2 §2.1, 2027-01-01):**
  - **Rust** (+ GPUI desktop, Phase 2): mature Windows toolchain; `image` crate (PNG/JPEG/WebP…), pure-Rust HEIC crates exist; PDF crates exist. GPUI pre-1.0 → pin revision.
  - **Pure Blood** (+ Blood `ui`): unique/showcase value; but pre-alpha, no backward-compat guarantee, Windows experimental, `pkg/image` has no HEIC/PDF.
- Probe outcome (spec §2.1): Rust image pipeline PASS on this machine (rustc/cargo 1.100.1, image 0.25.10); Blood 0.0.28 check OK but native link blocked (no Windows SDK) + pre-alpha + no HEIC/PDF → rejected for this repo. GPUI retained Phase-2 conditional on Windows SDK before M5.

Deferred-formats note (roadmap, intent §6): PDF output → HEIC input (decoder maturity/security review) → SVG rasterize → PDF input (parser attack-surface review, own evals). Each promotion needs a dependency + security review in a spec amendment before code; MVP exclusions stay fail-loud. No deferred format may enter MVP scope silently.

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

## Resolved in Stage 2 (ex-open questions — pointers to spec)

- Decode caps ✅ spec §2.4 (64 MiB / 60 MP / 30,000px); performance budgets ✅ spec §2.7; output naming ✅ spec §2.6.
- GPUI pinning: 0.3.0 attempted in probe; final rev locked at M5 after Windows SDK install (spec §2.1) — **only remaining item, owned by Stage 3/M5.**

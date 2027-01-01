# Implementation Plan — Upload Spec Shaper

> **Stage 1 · PLAN** · Parent: [intent.md](intent.md) · Status: ✅ Direction approved Stage 1 (Step 1.5) · Detailed work-package rewrite (Stage 2.5, 2027-01-01) — awaiting Stage 3 gate approval
> Lifecycle: Started Stage 1 (Plan) · Completed Stage 3 (Build — order/DoD finalized in `agent.md`) · Updated as milestones M1–M6 complete
> **Boundary:** this plan owns *what, order, dependencies, gates, estimates, risks*. `agent.md` (Stage 3) owns *how* — repo layout, commands, coding rules, DoD mechanics. Design of record is `spec.md`; this plan never duplicates it, only references it.

## Document control

| Item | Detail |
|---|---|
| Sources of truth | `spec.md` §§2.1–2.8 (design) · `intent.md` §§4–8 (principles, targets, decisions D1–D9) · P1 FR-01…18 · P2 TR-1…5 · `AUDIT-REPORT-2027-01-01.md` |
| Execution model | Solo builder + coding agent under `AGENTS.md` (think-before-coding, simplicity, surgical changes, verify-every-step) |
| Estimator basis | Effort ranges in weekends (no calendar dates); Stage-2 probe actuals (below) |
| Approval gates | Stage 3 gate (`agent.md` approved) → build starts · one git commit per approved milestone |
| Change control | Scope/format changes return to `intent.md` §6/§7 first, then spec amendment, then this plan. No silent scope expansion inside a milestone. |

## Execution sequence

```text
M0 Probe (complete) ─▶ M1 Parser+Spec ─▶ M2 Pipeline ─▶ M3 Verify+CLI ─▶ M4 Ship v0.1 CLI ─▶ M5 Desktop GPUI
                                                              │                                  │
                                                              └──── evals/hooks grow inside M1–M3 ─┘
M4 ─▶ M6a PDF output ─▶ M6b HEIC eval ─▶ M6c SVG (on demand) ─▶ M6d PDF input   (each a separate go/no-go)
```

Sequencing rules (locked Stage 1, unchanged):

1. **Evals are written with the code they test** — Stage 4 artifacts grow during M1–M3; Stage 4 formally completes the suite afterward.
2. **Desktop never precedes core** — M5 cannot start before M4's CLI is proven; the UI is a shell over M1–M3.
3. **One milestone = one demo-able increment** — if it can't be shown working, it isn't done.
4. **Deferred formats never block MVP** — M6 starts only after M4 ships; each item promoted singly via intent §6 gate.

## Milestones at a glance

| # | Milestone | Stage | Depends on | Estimate | Exit gate (summary) |
|---|---|---|---|---|---|
| M0 | D7 language probe | 2 ✅ complete | Stage 1 gate | hours (actuals below) | Rust locked, pinned; Blood rejected; GPUI SDK-blocked |
| M1 | Spec model + parser | 3→4 | M0 | 0.5–1 weekend | Parser evals green; loud failures only |
| M2 | Transform pipeline | 3 | M1 | 0.5–1.5 weekends | ≤byte target at exact dims on test photos |
| M3 | Verification + CLI hardening | 3→4 | M2 | 0.5–1 weekend | 100% verified successes; safety set green; hooks live |
| M4 | Ship CLI v0.1 | 3→5 touchpoint | M3 | 0.5 weekend | Clean-build + demo GIF; stranger can run from README |
| M5 | Desktop app (Phase 2) | 3 | M4 | 1.25–2.5 weekends incl. SDK | All screens + manual mode; `desktop-smoke` passed |
| M6 | Deferred formats a–d | Post-MVP | M4 | estimated per promotion gate | One format at a time, full gate cycle each |

Core (M1–M4) subtotal: **2–4 weekends** including eval-writing (catalog estimate was ~2 weekends before evals/probe learnings).

---

## M0 — D7 language gate probe ✅ Complete (evidence, not future work)

- **Objective:** choose the single language empirically on this Windows machine.
- **Actuals:** Rust 1.100.1 image pipeline PASS (320×240→200×230 JPEG, §2.1); Blood 0.0.28 installed, `check` OK, native link blocked (no Windows SDK); GPUI 0.3.0 resolved 644 packages, build blocked on the same SDK.
- **Recorded decision:** Rust locked; pins in spec §2.1; GPUI retained for M5 conditional on Windows SDK.
- **Exit:** ✅ met 2027-01-01 (spec §2.1, intent D7/D8).

## M1 — Spec model + deterministic parser

- **Owner:** builder + agent · **Depends on:** M0 · **Estimate:** 0.5–1 weekend
- **Inputs:** spec §2.2 (schema/units/validation), §2.3 (grammar), §2.8 (`parser-fixtures`, `parser-conflicts`); P1 FR-02/03.
- **Work:** `Spec` types + `validate()`; hand-written scanner (std only, no regex); pattern table §2.3 incl. defaults (bare size→at-most, bare pair→Exact, bare DPI→AtLeast); conflict/dedupe/unknown-leftover rules; scaffold the 20+ fixture corpus by §2.3 categories (collection grows through Stage 4).
- **Deliverables:** parser module + `Spec` model in the Stage-3 repo layout; fixture files with expected `Spec`/error per case.
- **Exit gate:** `parser-fixtures` + `parser-conflicts` green; ≥90% corpus target measurable with **0 silent mis-parses**; every §2.2 validation error reachable by a test.
- **Risks:** parser long-tail (mitigate: fixture-growth budget in M1, loud-fail guarantee).

## M2 — Transform pipeline

- **Owner:** builder + agent · **Depends on:** M1 · **Estimate:** 0.5–1.5 weekends
- **Inputs:** spec §2.4 (formats, caps, dimension solve, search, DPI), §2.2 modes; P1 FR-04/05/06/13.
- **Work:** slim `image` features (no default-features); sniff-not-extension; pre-decode caps (64 MiB/60 MP/30,000px); EXIF orient; normalize (GIF first frame, gray/CMYK/palette); strip metadata; dimension-solve table incl. center crop; alpha-flatten for JPEG; bounded encode search (lossy binary-search, lossless scale-step, ≤32 attempts/≤20 steps); DPI via explicit encoders.
- **Deliverables:** pipeline returning candidate bytes + typed errors (`InputTooLarge`, `UnsupportedInputFormat`, `ImpossibleConstraint`, `UnsupportedRequirement` for DPI-on-WebP/BMP/GIF).
- **Exit gate:** `pipeline-formats`, `pipeline-dims-table`, `byte-target-lossy`, `byte-target-lossless` green; typical photo ≤2s on dev machine (record hardware in eval output).
- **Risks:** encoder size non-monotonicity (mitigate: §2.5 verification is the guard, search only proposes); first-build times (mitigate: slim features, target-dir hygiene).

## M3 — Verification + CLI hardening + hooks

- **Owner:** builder + agent · **Depends on:** M2 · **Estimate:** 0.5–1 weekend
- **Inputs:** spec §2.5 (verification), §2.6 (CLI contract/exit codes/write rule), §2.7 (edges/perf); P1 FR-07…11; P2 TR-1/3/5.
- **Work:** independent verification module + report model; proof-table rendering; CLI flags/precedence, `--spec` JSON (deny unknown fields); output naming (never-overwrite suffixing), output-is-input & preflight checks, temp-then-rename write; safety corpus wiring; repo hooks (format/lint/test) per `agent.md` mechanics.
- **Deliverables:** working `specshape` CLI (unpolished visuals acceptable), hook scripts, snapshot expectations for proof output.
- **Exit gate:** `verification-mismatch`, `safety-caps`, `safety-malformed`, `cli-contract` green; 100% of success outputs verified; 0 network surface (dependency audit); hooks run clean.
- **Risks:** error-kind/exit-code drift (mitigate: single §2.6 map table reused by tests).

## M4 — Ship CLI v0.1

- **Owner:** builder + agent · **Depends on:** M3 · **Estimate:** 0.5 weekend
- **Inputs:** spec §2.6, P6 (build/release outline), §5 targets (demo ≤10s).
- **Work:** clean-target build into `PROJECT/build/`; update README from planned→actual commands; record demo GIF **from the shipped binary** (drop file → paste rules → compliant file → all-green table); version tag `v0.1.0` + changelog entry + SHA-256; known-limitations list (formats deferred, desktop pending).
- **Exit gate:** a clean checkout builds with one toolchain command; a stranger following README reaches a verified output; GIF reviewed frame-by-frame.
- **Note:** full P6/deploy completion remains Stage 5; M4 is the v0.1 package, not the final release process.

## M5 — Desktop app (Phase 2, GPUI + Manual Settings)

- **Owner:** builder + agent · **Depends on:** M4 · **Estimate:** 1.25–2.5 weekends incl. prerequisite
- **Inputs:** spec §2.6 (desktop/manual), ui-ux-design (P4), screen-outline-spec.html (Screens 02–07 + 04B), P1 FR-12/18.
- **Work (in order):**
  1. **Prerequisite gate:** install Windows SDK (VS C++ Build Tools/Windows SDK), re-run GPUI hello-window compile, pin final GPUI rev. *If GPUI still fails after SDK: stop — spec-amendment decision (egui/iced fallback + re-estimate) before any UI code grows.*
  2. Main window states Empty→Loaded→Spec Preview→Processing→Success→Error; native picker + drag-drop; parsed rows update live; keyboard path.
  3. **Manual Settings mode (04B):** format/size/dimension/aspect/DPI controls hard-capped (64 MiB · 30,000px · 60 MP · DPI 65,535), inline errors never clamp, reachable from parser errors prefilled.
  4. Follow-system dark mode; `gpui-component` primitives pinned; Open-folder via OS opener only.
- **Exit gate:** `desktop-smoke` checklist passed (all states + manual-mode cases + keyboard-only pass); manual and parsed specs produce identical verification behavior.
- **Risks:** GPUI API churn (pin rev; CLI remains shippable regardless); SDK install size/admin friction (schedule it as its own sub-task, not inside a coding session).

## M6 — Deferred formats (post-MVP, one gate at a time)

Each item repeats the full promotion cycle: **demand evidence → intent §6/D6 update → dependency+security review → spec amendment → evals → implementation → release**. No item estimates until its gate.

| Item | Scope sketch | Key review questions |
|---|---|---|
| M6a PDF output | Minimal writer embedding shaped JPEG (no parser) | Writer crate vs hand-rolled; DPI/page-size mapping |
| M6b HEIC input | Decode HEIC/HEIF via evaluated pure-Rust decoder | Output correctness on phone photos; decoder maturity/panics |
| M6c SVG input | Rasterize via renderer crate (on-demand only) | XML/renderer attack surface; sizing/DPI semantics |
| M6d PDF input | Compress existing PDF to byte target (extract/recompress/rewrite) | Parser choice; forms/signatures/fonts fidelity; largest security surface |
| (separate) | Batch mode + presets | Own intent/spec amendment; never bundled with a format promotion |

## Integrated test workstream (Stage 4, grows inside M1–M5)

| Suite | Lands in | Proves |
|---|---|---|
| `parser-fixtures`, `parser-conflicts` | M1 | ≥90% corpus, 0 silent mis-parses, conflict/unsupported kinds |
| `pipeline-formats`, `pipeline-dims-table` | M2 | Decode/encode matrix, every dimension-solve row |
| `byte-target-lossy`, `byte-target-lossless` | M2 | ≤limit search, `ImpossibleConstraint` honesty |
| `verification-mismatch`, `safety-caps`, `safety-malformed` | M3 | 100%-verified gate, caps, hostile inputs |
| `cli-contract` | M3 | Exit codes, naming, proof snapshots, precedence |
| `desktop-smoke` | M5 | Manual checklist incl. keyboard + manual-mode cases |

Hooks (format/lint/test) land in M3 and must pass before every milestone commit thereafter.

## Risk register

| Risk | Trigger/early signal | Mitigation (in-plan) | Contingency |
|---|---|---|---|
| Parser long-tail (real texts miss patterns) | Fixture pass-rate <90% or new `UnparsedClause` clusters | Fixture-growth budget; fail-loud (never wrong) | Manual mode is the product-level fallback; AI extractor only via new intent decision |
| GPUI churn / SDK friction | Hello-window still fails post-SDK; rev bumps break APIs | Pin rev; SDK as isolated sub-task; CLI-first ship order | egui/iced fallback by spec amendment (M5 gate) |
| Supply-chain drift | `image`/GPUI minor bumps change encoders | Cargo.lock committed; probe-resolved versions as baseline | Pin/revert per milestone; re-run eval suites |
| Build-time blowup | Default-features relapse; 644-package graphs | Slim features locked §2.4; target hygiene | Feature audit before M2/M5 exit gates |
| Scope creep (PDF/HEIC++) | "Just add…" during M1–M5 | Intent §6 boundary rule + M6 promotion cycle | Defer to M6 backlog entry, continue milestone |
| Single-builder continuity | Context loss between sessions | This plan + `agent.md` + per-milestone commits/GIFs as recovery points | Re-enter at last green milestone gate |

## Traceability (summary — normative map is spec §2.8)

FR-01…06 → M1/M2 · FR-07…11 → M3 · FR-12+18 → M5 (CLI `--spec` equivalent in M1/M3) · FR-13 → M2 · FR-14…17 → M6 gated · TR-1 → M2/M3 safety · TR-2 → M0 lock → all · TR-3 → M2/M3 · TR-4 → M2/M3 budgets · TR-5 → hooks/evals every milestone.

## Assumptions (defaults locked for implementation)

- Solo builder + coding agent; weekends are the capacity unit, no calendar promises.
- Rust pins from §2.1 stand until Cargo.lock supersedes them in Stage 3; GPUI final pin is an M5-entry deliverable, not an open design choice.
- Windows is the primary platform; macOS/Linux are stretch via the same codebase (Stage 5 decision).
- This plan completes only at the Stage 3 gate, when `agent.md` is approved and this document's per-milestone DoD wording is confirmed against it. Until then M1–M6 are future work; M0 is the only completed milestone.

# Project Requirements — Upload Spec Shaper

> **Stage 1 · PLAN** · Parent: [intent.md](intent.md) · Status: ✅ Direction approved Stage 1 (Steps 1.1–1.6) · Completed Stage 2 (2027-01-01)
> Lifecycle: Started Stage 1 (Plan) · Completed Stage 2 (Design — FRs frozen & mapped to acceptance criteria in spec.md)
> Requirement-level only. *How* each requirement is met technically lives in
> [technical-requirements.md](technical-requirements.md) / `spec.md` (Stage 2).

## Purpose

Define **what the product must do** (and must not do), traceable to the problem
and principles in `intent.md` §§1–6. IDs (`FR-*`) are stable for later traceability
into `spec.md` acceptance criteria and Stage-4 evals.

## Product goals

| ID | Goal |
|---|---|
| G1 | Any person can make a file portal-compliant without websites, accounts, or guesswork |
| G2 | User documents (identity photos/files) never leave their machine |
| G3 | Compliance is *proven* by re-inspection, not promised |
| G4 | Small, focused tool a solo developer can build and maintain |

## Functional requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-01 | Accept a local input image (path via CLI / drop-or-select via desktop) | MVP |
| FR-02 | Accept portal requirements as pasted text (CLI argument / desktop text box) | MVP |
| FR-03 | Extract structured constraints: output format, max file size, width/height, aspect ratio, DPI | MVP |
| FR-04 | Convert the input to the required format | MVP |
| FR-05 | Resize/crop to required dimensions & aspect ratio | MVP |
| FR-06 | Compress/re-encode to **≤ max bytes**, as close to the limit as possible (not a guessed quality) | MVP |
| FR-07 | Re-inspect the produced file and verify **every** extracted constraint | MVP |
| FR-08 | Report a plain-language proof table (✓ per constraint) on success; clear reason + **no unverified output file** on failure | MVP |
| FR-09 | Never overwrite or modify the original input; write a new, clearly named output | MVP (Safety) |
| FR-10 | Work fully offline: **zero network calls, no AI model in v1** | MVP (Safety) |
| FR-11 | CLI interface (`specshape <file> --to "<requirements>"` — final syntax in `spec.md`) | MVP |
| FR-12 | Desktop interface over the same core (drop file, paste text, preview, results) | Phase 2 |
| FR-13 | Input/output formats = whatever the chosen single language's own libraries support | MVP (list locked in `spec.md`, see D6/D7) |
| FR-14 | PDF output (minimal writer) | Post-MVP, conditional (D6) |
| FR-15 | PDF input / compress-existing-PDF-to-target | Post-MVP, conditional (D6) |
| FR-16 | HEIC input | Post-MVP, conditional (D6) |
| FR-17 | Batch mode ("shape this folder for this portal") | Stretch |
| FR-18 | Manual output settings mode (desktop): user sets format/max-size/width/height/aspect/DPI directly, capped at supported maxima; builds the same Spec; reachable from parser-error state prefilled with parsed fields | Phase 2 (CLI equivalent: --spec, MVP) |

> FR-14…17 are the post-MVP roadmap (intent §6): **PDF output first**, then HEIC input evaluation, then PDF input (largest). Until promoted, PDF/HEIC/SVG/AVIF inputs and PDF targets fail loud as unsupported — tracked in implementation-plan M6, not dropped.

## Boundaries (from intent.md §6)

Out of scope: cloud/accounts/ads · AI vision or generative editing · portal
auto-submit · general image editor/PDF suite.

## Success measures (agreed at Step 1.6 — targets in intent.md §5)

- Parser: ≥90% of the agreed 20+ fixture corpus correct; **0 silent mis-parses** — failures are loud, never silent guesses
- **100%** of "success" outputs pass FR-07 verification in tests
- Zero network calls in v1 (auditable — no networking dependency in core)
- Non-developer flow (file + text → compliant file) completes in under 60 seconds; CLI transform under 10 seconds on the dev machine

## Resolved in Stage 2 (ex-open questions — pointers to spec)

- KB = 1024 bytes ✅ spec §2.2 (KiB/MiB explicit; per-fixture exceptions recorded in evals, Stage 4).
- Crop vs pad ✅ spec §2.4: center crop-to-fill, no pad in v1; user choice not offered in v1.
- Output naming ✅ spec §2.6: `<stem>_compliant.<ext>` + suffix, never overwrite.
- Format list (D7) ✅ locked spec §2.1/§2.4: Rust, decode/encode subsets; PDF/HEIC deferred roadmap (intent §6).

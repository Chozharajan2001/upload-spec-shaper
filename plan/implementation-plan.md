# Implementation Plan — Upload Spec Shaper

> **Stage 1 · PLAN** · Parent: [intent.md](intent.md) · Status: ✅ Direction approved Stage 1 (Step 1.5) — completion in Stage 3
> Lifecycle: Started Stage 1 (Plan) · Completed Stage 3 (Build — order/DoD finalized in agent.md) · Updated as milestones M1–M6 complete
> Milestone sequence for the *whole* project, mapped to the 5 stages.
> **No code is written in Stage 1.** Detailed build instructions → `agent.md` (Stage 3).

## Milestones

| # | Milestone | Stage | Depends on | Done when (intent level) |
|---|---|---|---|---|
| M0 | **D7 language gate probe** — hello-probe both candidates on this Windows machine (install, image decode→resize→encode, tests) | 2 (design start) | Stage 1 gate approved | `spec.md` records probe scores + chosen single language, pinned version |
| M1 | **Parser + Spec model** — deterministic requirement-text parser, 20+ real fixtures scaffolded | 3 build → 4 test | M0 | Fixture evals pass; unparsable text fails loudly |
| M2 | **Transform pipeline** — decode (with caps) → flatten/crop/resize → bounded binary-search recompress to byte target | 3 build | M1 | Test photos hit ≤ target bytes at exact requested dims |
| M3 | **Verification + CLI hardening** — re-inspect output, proof table, exit codes, malformed-input safety, no-overwrite rule | 3 build → 4 test | M2 | Property tests: success ⇒ always compliant; safety set green |
| M4 | **Ship v0.1 (CLI)** — README demo GIF, one-command build/run via chosen toolchain | 5 (deploy, later) | M3 | Stranger can build/run from README alone; GIF shows full loop |
| M5 | **Desktop app (Phase 2)** — GPUI main window (Rust locked §2.1; WinSDK prerequisite before M5) per ui-ux-design.md over same core, incl. **Manual settings mode** (spec §2.6, FR-18) | 3 build | M4 | Drop→paste→shape→✓ table on screen; manual mode builds identical Spec; keyboard path works |
| M6 | **Deferred formats roadmap (after MVP M4 ships; order matters):** M6a PDF output (minimal writer) → M6b HEIC input (decoder eval) → M6c SVG rasterize (on demand) → M6d PDF input compression (largest; own spec+evals) · batch/presets as separate stretch items | Post-MVP | M4 (+M5 parallel OK) | Each promoted one at a time via intent §6 gate → spec amendment → evals; MVP never blocked by M6 |

## Sequencing rules

1. **Evals are written with the code they test** (Stage 4 artifacts grow during M1–M3), even though Stage 4 is formally after `agent.md`.
2. **Desktop never precedes core.** M5 cannot start before M4's CLI is proven — UI is a shell over M1–M3.
3. **One milestone = one demo-able increment.** If a step can't be shown working, it isn't done.
4. **No milestone silently expands scope** — new formats/features go through intent.md §6/§7 first.

## Estimates (intent level, updated with Stage-2 probe actuals; firm up in agent.md)

- M0 probe: hours, time-boxed (kill criterion: candidate fails Windows probe → eliminated)
- Probe actuals (Stage 2): image default-features build 6m03s (slim features in spec 2.4); GPUI resolved 644 packages but WinSDK-blocked - allow Windows SDK install time inside the M5 estimate.
- M1–M3 core: ~2 weekends (catalog estimate for #09 — fastest build in the catalog) + eval-writing time
- M5 desktop: +1–2 weekends depending on GPUI learning curve (after Windows SDK prerequisite)
- M6: open-ended stretch, each item separate go/no-go

## Key risks to sequence against

- Toolchain surprises (M0 exists precisely to surface them first)
- Parser long tail discovered at M1 fixture step — budget fixture-growth time
- GPUI API churn — pin exact version/rev at M0/M5; CLI (M4) remains shippable regardless






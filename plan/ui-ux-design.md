# UI/UX Design — Upload Spec Shaper

> **Stage 1 · PLAN** · Parent: [intent.md](intent.md) · Status: ✅ Direction approved Stage 1 (Step 1.3) · Completed Stage 2 (2027-01-01)
> Lifecycle: Started Stage 1 (Plan) · Completed Stage 2 (Design — screens/states specced) · Validated Stage 3/5 when desktop is built (M5)
> Design *direction* only. Pixel-level screens/components → `spec.md` (Stage 2).
> Desktop framework locked (D7/D8): **GPUI (Rust) is the visuals-first
> choice** (best polish ceiling of GPUI/iced/egui; also Zed-ecosystem relevant).

## UX principles

1. **Trust is visible.** Always show: "🔒 Everything stays on this device — no uploads, no account."
2. **Show your working.** Parsed constraints appear *before* shaping, in plain words, so the user can catch a mis-parse.
3. **Proof, not promises.** Results are a checklist with ✓/✗ + text (never color alone).
4. **Plain-language errors.** Every failure says what happened and what to do next.
5. **Manual escape hatch.** If pasted rules can't be parsed confidently, offer Manual settings (same Spec, capped at supported maxima) prefilled with whatever parsed — the user is never stuck rewording forever.
6. **One job per screen.** This tool shapes one file to one spec. No dashboards, no settings mazes.

## Screen inventory (plan level)

| Screen/state | Contents |
|---|---|
| Empty state | Big drop-zone ("Drop your photo here — or click to choose"), requirements box hint, privacy note |
| Loaded | Original preview thumbnail + original facts (format · size · dimensions) |
| Spec preview | Parsed constraints as readable rows (format, max size, dimensions, aspect, DPI) — user sanity-check point |
| Manual settings (04B) | Manual-mode variant of Spec Preview: direct format/size/dimension/aspect/DPI controls within supported caps, same Spec (spec §2.6) |
| Processing | Brief progress (“Shaping… compressing to under 100KB”) |
| Success | Before/after previews, ✓ checklist table, output filename/location, "Open folder" action |
| Error states | Per app-flow failure branches — specific, calm, actionable |

## Visual direction

- Modern native look: card-based layout, generous spacing, rounded corners, soft shadows.
- Neutral base (light or dark following system) + one accent color; **green reserved for verified ✓**.
- Big, legible type; the checkmark table is the hero element (it's also the README GIF).
- Dashed drop-zone affordance; thumbnails keep the user's own photo front-and-center.
- Motion: minimal — a short progress shimmer; no decorative animation theater.

## CLI UX (same story, text form)

- One command, understandable output: understood constraints → result table → output path.
- Exit code 0 = verified compliant; non-zero = failed with reason. Scripts can rely on it.

## Accessibility intent

- Keyboard-only path through the whole desktop flow; visible focus states.
- Status conveyed by symbol + word, not color alone; sufficient contrast on ✓/✗ rows.

## Resolved in Stage 2 (ex-open questions)

- ✅ Framework locked (D7/D8): GPUI (Rust), conditional on Windows SDK before M5; egui/iced fallback only if GPUI fails after SDK at the M5 gate (spec §2.1).
- ✅ Dark-mode resolved in spec §2.6: follow system appearance, no in-app toggle in v1.
- ✅ GPUI component direction resolved in spec §2.6 (gpui-component primitives); exact API pinned at Stage-3 build.
- **Deferred formats (post-MVP roadmap):** picker format hint + unsupported-format messages update when PDF output / HEIC input / SVG / PDF input are promoted (intent §6) — UI text is part of each promotion, not an afterthought.







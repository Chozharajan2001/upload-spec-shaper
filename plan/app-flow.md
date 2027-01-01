# App Flow — Upload Spec Shaper

> **Stage 1 · PLAN** · Parent: [intent.md](intent.md) · Status: ✅ Direction approved Stage 1 (Step 1.3) · Completed Stage 2 (2027-01-01)
> Lifecycle: Started Stage 1 (Plan) · Completed Stage 2 (Design — flows detailed & frozen in spec.md)
> Intent-level journey for both interfaces. Exact commands/screens/controls → `spec.md`.

## Core entities flowing through every path

`InputFile` → `RequirementText` → `Spec` (parsed constraints) → `ShapedFile` → `VerificationReport`

## Main flow — CLI (MVP)

1. User runs: `specshape <file> --to "<portal requirements>"`
2. Tool reads the local file → checks it is readable & within safety limits
3. Tool parses requirement text → `Spec` → **shows the understood constraints**
4. Tool transforms: convert format → resize/crop → bounded search to hit byte target
5. Tool re-inspects output → verifies every constraint
6. **Success:** writes new file (original untouched) + prints ✓ proof table, exit 0
7. **Failure (any step):** prints plain reason, writes no unverified output, exit ≠ 0

## Main flow — Desktop (Phase 2, same core)

1. Open app → empty state invites: *"Drop a photo, paste the portal's rules"*
2. Drop/select file → show preview + original facts (format, size, dimensions)
3. Paste requirements → show parsed constraints as readable rows user can sanity-check
3b. **Or toggle Set manually** — direct controls build the identical Spec (caps §2.4); reachable prefilled from parser errors (04B).
4. User clicks **Shape it** → progress state (work is local; brief)
5. Result: before/after thumbnails + ✓/✗ checklist per constraint + output location
6. User opens/saves the compliant file themselves (no auto-upload, ever)

## Failure branches (must exist in every interface)

| Situation | Flow response |
|---|---|
| File missing/corrupt/unsupported format | Stop early; say what was wrong; nothing written |
| File absurdly large (pixel/byte caps) | Reject with limit explained; no partial decode |
| Requirements text unparsable / contradictory | Show what could not be understood; offer **Manual settings** (prefilled with any fields that did parse) or rewording; never guess silently |
| Constraints impossible (e.g. exact large size under tiny byte cap) | Report which constraint cannot be met; write nothing unverified |
| Output path already exists | New unique name or explicit user confirmation — never silent overwrite |
| Transform succeeds but verification fails | Discard output; report mismatch (core bug guardrail) |

## Deferred formats (post-MVP flows, added when promoted)

- **PDF/HEIC/SVG input today:** the existing unsupported-format failure branch (stop early, say why, nothing written).
- **When promoted (after MVP, intent §6 roadmap):** PDF-output flow reuses Screen 06 success with a PDF artifact; HEIC input joins the loaded-file step; PDF-input compression gets its own flow + failure branches in a spec amendment. Until then no flow may half-handle these formats.

## Privacy flow rule

At no step does any file content, filename, or metadata leave the device.
The only text that ever exists outside the transform is the user's own
requirement text — and in v1 even that never leaves the machine (no AI, no network).





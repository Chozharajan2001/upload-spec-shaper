# Upload Spec Shaper

> Make any file meet any upload portal's requirements — format, size, dimensions, DPI — automatically, locally, and verifiably.

**Status:** CLI v0.1.0 shipped (Stages 1–3 core complete) · Desktop (M5) next. See the demo below.
**Language:** Rust (single-language codebase, D7 locked) · CLI first, GPUI desktop in Phase 2

## Demo

![Upload Spec Shaper demo](docs/demo.gif)

_Recorded from the release binary: one command → compliant file → ✓ proof table (6 seconds)._

## The problem

Portals demand oddly specific uploads — *"JPEG under 100KB, 200x230 pixels"* — and people cope with ad-covered compressor websites (uploading passport photos to strangers) or Paint-and-guesswork, causing rejected submissions and privacy risk with identity documents.

- "Super useful for uploading on government websites — they really love limiting uploads." — Hacker News, 2025
- "Is there a .pdf tool which allows compression to a defined file size?" — Hacker News, 2021
- "Most apps I tried were bloated, required signups, or uploaded files to the cloud." — Hacker News, 2025

## How it will work

```text
file + requirements ─▶ parse (or set manually) ─▶ Spec ─▶ transform ─▶ verify ─▶ compliant file + proof table
```

1. **Paste the portal's rules** — a deterministic parser (no AI) extracts format, max size, dimensions, aspect ratio, DPI. Anything it can't place fails loudly, never guesses.
2. **Or set them manually** — direct controls for format/size/dimensions/aspect/DPI, hard-capped at supported maxima. Same underlying `Spec`, same pipeline.
3. **Transform locally** — convert, resize/crop, and binary-search recompression until the byte target is hit exactly.
4. **Verify, then write** — output bytes are re-inspected against every constraint; only a fully green proof table produces a file. Your original is never touched.

CLI (v0.1.0):

```text
specshape photo.jpg --to "JPEG under 100KB 200x230px"
# or: specshape photo.jpg --spec spec.json [--output path]
```

Desktop (Phase 2, GPUI): drop file → paste rules or set manually → check the parsed spec → Shape it → before/after + ✓ checklist.

## Safety first

- **100% local.** No uploads, no accounts, no telemetry, no network in v1.
- **No AI model.** Parsing is deterministic rules over templated portal wording — a model never sees your photo, PDF, filename, or metadata.
- **Verified or failed.** Unverifiable output is never written; malformed files are rejected safely under hard decode caps.

## Formats

**MVP (images):** decode JPEG/PNG/WebP/GIF(first frame)/BMP/TIFF/PNM → encode JPEG/PNG/WebP/BMP/GIF.

**Deferred roadmap (post-MVP, one gate at a time):** PDF output → HEIC input → SVG input → PDF input compression. Until promoted, those fail loud as unsupported — see intent §6.

## Build & run (v0.1.0)

```text
cargo build --release            # artifact: build/cargo/release/specshape(.exe)
copy build\cargo\release\specshape.exe build\specshape.exe   # optional stable path + checksum
build\specshape.exe photo.png --to "JPEG under 100KB 200x230px"
build\specshape.exe photo.png --spec spec.json
cargo test                       # full suite (67 tests at v0.1.0)
```

Requires the pinned Rust toolchain (`rust-toolchain.toml`: stable GNU host, 1.100.1 here). The Windows SDK is **not** needed for the CLI — only for the Phase-2 GPUI desktop (M5).

## Project status & docs

| Stage | Deliverable | State |
|---|---|---|
| 1 · Plan | [plan/intent.md](plan/intent.md) + P1–P6 in [plan/](plan/) | ✅ Complete |
| 2 · Design | [spec.md](spec.md) | ✅ Complete |
| 2.5 · Visual spec | [screen-outline-spec.html](screen-outline-spec.html) (print-ready wireframes) | 📝 In review |
| 3 · Build | `agent.md` + Rust implementation | ✅ CLI core shipped (v0.1.0) |
| 4 · Test | evals + hooks | ⏳ Later |
| 5 · Deploy & support | release/support process | 🔄 In progress (v0.1.0) |

Start with [plan/intent.md](plan/intent.md) for why/how-gates-work, [spec.md](spec.md) for exactly what gets built, and [AGENTS.md](AGENTS.md) for working instructions.

## Prerequisites

- Rust toolchain (`rustc/cargo 1.100.1` used in the Stage-2 probe) for the CLI/core
- Windows SDK **only** for the Phase-2 GPUI desktop build (probe-documented prerequisite, spec §2.1)

---

*Idea #09 from The Friction Catalog (Dec 2026): "make this file meet this form's requirements." License: TBD at the deploy stage.*

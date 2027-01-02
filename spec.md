# Spec — Upload Spec Shaper

> **Stage 2 of 5 · DESIGN — COMPLETE ✅ (2027-01-01)**
> Parent: [plan/intent.md](plan/intent.md) · Inputs: plan/P1–P6 (Stage 1, committed `ac29125`)
> This file is the Stage 2 deliverable: *what exactly gets built.*
> Ends only at the Stage 2 gate (§2.8) with user approval + commit. No code in Stage 2.

## 2.1 M0 — D7 language probe (complete 2027-01-01)

Criteria (approved Stage 1, Step 1.8): Windows stability · format coverage ·
PDF/HEIC path · UI/visuals · build time · learning goal. Probes ran in
workspace-root `tools/probes/` (outside the git repo), this Windows machine.

### Evidence

**Rust (core): PASS.**
- `rustc 1.100.1` / `cargo 1.100.1` preinstalled; pure-`rustc` hello compiled + ran.
- Image probe (`tools/probes/rust-image-probe`, `image` crate): synthesized
  320x240 PNG → decoded → `resize_exact(200,230)` → JPEG-encoded (4,808 bytes)
  → decoded back at exactly 200x230. Output: `PASS rust-image-probe`.
- First-build time 6m03s with `image` default features (AVIF/EXR/etc.) — spec
  §2.4 must slim features to what formats we ship.

**Rust + GPUI (desktop): BLOCKED on machine prerequisite.**
- GPUI hello-world (official example, `gpui 0.3.0` + `gpui_platform 0.3.0`)
  resolved 644 packages, then failed: `gpui_renderer_d3d11` build script
  panicked — *"Failed to find the Windows SDK"*.
- This machine has no Windows SDK/MSVC libraries (see Blood doctor below).
  GPUI Phase 2 therefore carries a recorded prerequisite: install Windows SDK
  (VS Build Tools C++ workload / Windows SDK) before M5. Not a GPUI rejection.

**Pure Blood: installed, frontend OK, native build BLOCKED (same prerequisite).**
- Installer (per-user, SHA-verified): `Blood 0.0.28` installed to
  `%LOCALAPPDATA%\Programs\Blood`; `blood --version` works.
- `blood new` + `blood check`: ✅ `ok: check`.
- `blood test`: refused — native emit `cc exit 124: timed out (--version)`.
- `blood run`: native link failed — `kernel32.lib`, `msvcrt.lib`, `ucrt.lib`,
  `ws2_32.lib` etc. not found; doctor warns Windows SDK/MSVC missing
  (clang/lld-link from WinLibs present; LLVM-C.dll absent, clang fallback).
- Upstream format limits also apply: `pkg/image` has no HEIC/PDF.

### Scores (evidenced)

| Criterion | Rust + GPUI | Pure Blood |
|---|---|---|
| Windows stability | ✅ core toolchain + image pipeline run today; ⚠️ GPUI needs WinSDK | ❌ check OK, native test/run blocked (WinSDK) + pre-alpha path |
| Format coverage | ✅ PNG/JPEG proven locally; `image` crate breadth documented | ⚠️ `pkg/image` formats documented; no local encode proof (link blocked) |
| PDF/HEIC path | ⚠️ crates exist, untested locally | ❌ none in `pkg/image` |
| UI/visuals | ⚠️ GPUI best visuals (Stage 1); compile blocked on WinSDK | ⚠️ `ui` pkg; untested (same blocker) |
| Build time | ⚠️ image first build 6m03s (default features — slim in spec); GPUI graph 644 pkgs | ⚠️ install fast; native build blocked |
| Learning goal | Medium-high (employable; GPUI = Zed-relevant) | High uniqueness, high friction on this machine |

### Decision — D7 LOCKED: Rust

- **Chosen:** Rust (single language). Pins: `rustc/cargo 1.100.1` (installed);
  `image 0.25.10` (probe-resolved; final lock in Cargo.lock during build);
  GPUI `0.3.0` attempted.
- **Rejected: pure Blood** — native build cannot link on this machine today
  (missing Windows SDK, `cc` timeout in tests), pre-alpha churn, and no
  HEIC/PDF path. Revisit only as a separate experiment, never as this repo's base.
- **D8 disposition:** GPUI **retained as the Phase-2 desktop target** (visuals +
  Zed relevance), *conditional* on installing the Windows SDK before M5.
  egui/iced remain fallbacks if GPUI+SDK fails at that gate.
## 2.2 Spec schema (approved 2027-01-01)

The `Spec` is the single structured contract between parser (§2.3), pipeline
(§2.4), and verification (§2.5). No stage communicates with raw requirement text.

### Fields

| Field | Type | Unit / meaning | Invariant |
|---|---|---|---|
| `schema_version` | `u8` (const `1`) | future `--spec` JSON versioning (§2.6) | always `1` in v1 |
| `format` | `Option<OutputFormat>` | target format; `None` = keep input format | — |
| `max_bytes` | `Option<u64>` | maximum output size **in bytes** (post unit conversion) | `> 0` |
| `width` | `Option<DimConstraint>` | target width constraint | inner `> 0` |
| `height` | `Option<DimConstraint>` | target height constraint | inner `> 0` |
| `aspect_ratio` | `Option<f64>` | width/height ratio (e.g. `200:230` → 0.8696) | finite, `> 0` |
| `dpi` | `Option<DpiConstraint>` | density constraint | inner `> 0` |

```text
DimConstraint = Exact(u32) | AtMost(u32) | AtLeast(u32)   // independently for width/height
DpiConstraint = AtLeast(u32) | Exact(u32)                  // "minimum 600 DPI" → AtLeast
OutputFormat  = Jpeg | Png | WebP | Bmp | Gif              // candidate set; final enablement §2.4
```

Every field is optional individually (a portal may constrain only size), but a
spec with **all constraint fields `None` is invalid** (`EmptySpec`): there would
be nothing to shape or verify.

### Unit rule (parked question — resolved)

| Written | Bytes |
|---|---|
| `B` | ×1 |
| `KB`, `KiB` | ×1024 |
| `MB`, `MiB` | ×1024² |
| `GB`, `GiB` | ×1024³ |

- Rationale: portal convention — *"100KB"* in every evidence quote means 102,400
  bytes to the portal's checker, regardless of SI definitions. KiB/MiB spellings
  are accepted as the same values (no decimal/binary trap for users).
- Decimal quantities (`1.5MB`) are permitted: bytes = `round(quantity × factor)`,
  computed with checked `u128` intermediate; result `> u64::MAX` → validation error, never wrap.
- Per-fixture exceptions, if a real portal proves decimal, are recorded in evals (Stage 4) — not silent.

### Format candidates (from `image 0.25.10`, verified in probe source)

- **Input decode candidates** (`ImageFormat`): PNG, JPEG, GIF, WebP, PNM, TIFF,
  TGA, DDS, BMP, ICO, HDR, EXR, Farbfeld, AVIF, QOI, PCX — **final enabled subset locked in §2.4**
  (default-features build took 6m03s; exotic decode surfaces are also attack surface, §2.7).
- **Output targets (portal-realistic):** JPEG, PNG, WebP, BMP, GIF only.
  TIFF/TGA/QOI/AVIF/EXR/HDR encoders are excluded from the candidate enum —
  portals don't demand them and they cost build time. PDF is not an
  `OutputFormat` yet (post-MVP conditional, D6).

### Validation (`validate(spec)` — design errors, §2.3 owns text→value rules)

`EmptySpec` · `ZeroMaxBytes` · `ZeroDimension` · `ZeroDpi` ·
`NonFiniteAspect` · `NonPositiveAspect` · `UnitOverflow` (converted size > u64)
· `DimensionOverflow` (parsed value > u32::MAX).
Cross-field conflicts (e.g. exact 200×230 *and* aspect 1:1) are **not** schema
validation — parser §2.3 reports them against the text; tolerance lives in §2.5.

## 2.3 Parser grammar (approved 2027-01-01)

Deterministic, hand-written scanner over Rust `std` only — **no regex crate**
(finite portal grammar; avoids a dependency and ReDoS surface; every pattern
below is a fixed token sequence). Same input text always yields the same
`Spec` or the same error. Implemented in Stage 3; corpus in Stage 4.

### Pipeline

1. **Normalize:** `×`/`✕` → `x`; strip thousands commas between digits
   (`1,000` → `1000`); collapse whitespace; match keywords case-insensitively.
2. **Scan** for the patterns below, recording consumed spans.
3. **Leftover check:** any digit or unit/format token in unconsumed text →
   `UnparsedClause` (see Fail-loud). Filler words (*must be, photograph, please,
   in color*) may remain.
4. **Validate** the built `Spec` (§2.2 errors propagate unchanged).

### Patterns (defaults approved)

| Kind |recognized forms | → `Spec` |
|---|---|---|
| Format | `jpeg`/`jpg`→Jpeg · `png` · `webp` · `bmp` · `gif` (whole words) | `format` (absent = keep input) |
| Size | comparator (`under`, `below`, `less than`, `maximum`, `max`, `up to`, `at most`, `no more than`, `≤`/`<`) **or bare** + number + unit (`B/KB/KiB/MB/MiB/GB/GiB/bytes`) | `max_bytes` (bare → AtMost semantics; §2.2 unit rule) |
| Dimension pair | `200x230`, `200 x 230 px`, `200×230 pixels` | `width=Exact(200), height=Exact(230)` |
| Labelled dimension | `width: 200px`, `height 230` (+ optional min/max/exact wording in clause) | that side; bare → `Exact` |
| Single dimension | `200px wide`, `230 pixels tall` | that side `Exact` |
| Aspect | `aspect ratio 1:1`, bare `4:3`, `square` only via `1:1` token | `aspect_ratio = w/h` (f64) |
| DPI | number + `dpi`/`ppi`, comparators `minimum/at least` → AtLeast, `exactly` → Exact, **bare → AtLeast** | `dpi` |

Numbers: digits with optional `,` groups and one `.` decimal (`1.5MB`); unit
conversion/overflow exactly per §2.2 (`UnitOverflow`, `DimensionOverflow`).

### Worked examples

| Text | Result |
|---|---|
| `Photograph must be JPEG, under 100KB, 200x230 pixels` | `Jpeg · ≤102400 B · 200×230 Exact` |
| `Image must be exactly 300x300px, minimum 600 DPI` | `300×300 Exact · dpi ≥600` |
| `PNG, max width 1200px, at least 100KB` | **`UnsupportedRequirement`** — whole parse fails, nothing shaped from a partial spec (min-size not in §2.2 schema — loud, not dropped) |
| `PDF only, max 500KB` | **`UnsupportedRequirement`** (PDF target recognizably out of v1 enum, D6) |
| `JPEG under 100KB, JPEG, 200x230` | dedupe `jpg/jpeg` → `Jpeg · ≤102400 · 200×230` |
| `photo 200x230, size 100KB tall` | **`UnparsedClause`** (`100KB tall` cannot be assigned — never guessed) |

### Conflicts, duplicates, derivation

- Same field + same mode + same value repeated → **dedupe** (one constraint).
- Same field, different value or mode → **`Conflicting{field, values}`**, stop.
- Exact width+height **and** aspect: both fields kept as written; parser never
  derives one from the other (consistency is verification's job, §2.5).
- Width + aspect without height: both kept; pipeline §2.4 decides satisfiability.

### Fail-loud error kinds (wording/exit codes are §2.6)

| Error | When |
|---|---|
| `Conflicting` | duplicate field, differing value/mode |
| `UnparsedClause` | leftover digit/unit/format token after scanning |
| `UnsupportedRequirement` | recognized but out-of-schema: PDF/TIFF/AVIF/HEIC/SVG target, min-size, max-DPI, inch/cm units |
| §2.2 validation errors | zero/overflow/non-finite/empty spec, propagated |

Guarantee this buys: **0 silent mis-parses** (Stage 1 target) — anything the
parser cannot place in the `Spec` is an error the user sees.

### Fixture categories (Stage 4 corpus — collect real texts per category)

format+size · exact-pair+size · size-only · format-only · single-side max ·
single-side min · aspect-only · aspect+dims · DPI-min combos · synonym/dedupe
repeats · decimal/comma numbers · MB/KB unit variants · conflicting duplicates ·
impossible constraints · unsupported PDF · unparsable leftover clauses.

## 2.4 Pipeline algorithm (approved 2027-01-01)

Deterministic transform in Rust over the `image` crate. Stage 3 implements;
Stage 4 tests. All sizes below are hard caps checked *before* full decode.

### Enabled formats (locked)

| Direction | Enabled | Excluded (sniffed → `UnsupportedInputFormat`, §2.6 wording) |
|---|---|---|
| Decode | JPEG, PNG, WebP, GIF (first frame), BMP, TIFF, PNM | AVIF, DDS, ICO, HDR, EXR, Farbfeld, QOI, PCX, HEIC/HEIF, PDF, SVG |
| Encode | JPEG, PNG, WebP, BMP, GIF (= §2.2 `OutputFormat`) | same excluded set |

Cargo slimming: `image = { version = "0.25.10", default-features = false,
features = ["jpeg","png","gif","webp","bmp","tiff","pnm"] }` (verified feature
names in crate source; final lock in Cargo.lock, Stage 3). The probe's 6m03s
default-features build (AVIF/EXR/…) is exactly what this avoids. No `rayon`.

### Safety caps (checked pre-decode)

| Cap | Value | Enforcement point |
|---|---|---|
| Input file size | ≤ 64 MiB (67,108,864 B) | stat before read |
| Pixel count | ≤ 60,000,000 px | header probe (`into_dimensions`) before allocation |
| Each dimension | ≤ 30,000 px | header probe |

Exceeding any cap → `InputTooLarge` error; never partially decoded.

### Step sequence

1. **Sniff** true format from bytes (never trust extension); unsupported → error above.
2. **Caps-check** (stat + header dimensions) → decode.
3. **Orient:** apply EXIF orientation (1–8) to pixels; invalid tag → treat as normal.
4. **Normalize:** GIF → first frame; grayscale/CMYK/palette → `Rgb8`/`Rgba8` working image.
5. **Strip metadata:** output is encoded fresh from pixels — no source EXIF/GPS/comments copied (privacy + size determinism). DPI is re-applied explicitly at encode (below).
6. **Dimension solve** (table below) → target canvas via center crop (if forced) + Lanczos3 resize.
7. **Alpha:** flatten onto white **before JPEG only** (other enabled encoders preserve alpha).
8. **Encode search** (below) → candidate bytes. 9. Hand candidate to verification (§2.5); pipeline itself writes no final file.

### Dimension solve

Crop-vs-pad **decided: center crop-to-fill** for exact/aspect-forced canvases
(passport expectation; no pad/letterbox in v1). General algorithm:
canvas aspect = exact-pair aspect if both Exact, else spec `aspect_ratio` if
present, else input aspect (no crop); then scale to satisfy side constraints:

| Constraints | Result |
|---|---|
| Exact W+H | center-crop to W:H, resize exactly W×H |
| Exact one side + aspect | derive other side (round nearest), resize exact |
| Exact one side only | set that side exact, other side unchanged |
| AtMost W/H (either/both) | preserve canvas aspect, scale **down only** to fit |
| AtLeast W/H | preserve canvas aspect, scale **up allowed** (Lanczos) to meet minimum |
| Aspect only | center-crop to aspect at current scale (shrink one side), no resize |
| Exact side vs AtMost other conflict | `ImpossibleConstraint` (loud; never silently violate either) |
| No dimension/aspect constraints | canvas = input pixels unchanged |

Rounding: nearest integer, minimum 1; Exact sides are exact by construction (`resize_exact` semantics).

### Encode byte-target search (bounded: ≤32 encode attempts total, ≤20 scale steps)

Target format = spec `format`, else input format. No `max_bytes` → single
encode at default quality **90** (lossy) / encoder defaults (lossless).

- **Lossy (JPEG only):** binary-search the greatest quality in `1..=100` whose
  bytes ≤ `max_bytes` (~7 encodes). Monotonicity is *not* trusted — §2.5 verifies the chosen candidate.
- **Lossless (PNG/BMP/GIF/WebP):** encode once; quality search does not apply. (WebP via `image` 0.25.10 is lossless-only — probe-verified API — so it sits in this class, not lossy.)
- **Still over limit:** if any Exact side locks the canvas → `ImpossibleConstraint`.
  Otherwise scale longest edge ×0.9 (round, ≥1px) and retry — ≤20 steps, ≤32 encodes overall.
- Termination is structural: counters above; loop cannot run unbounded.

### DPI

Pixels never change for DPI. When `dpi` is present, set density on explicit
encoders: JPEG JFIF density via `set_pixel_density`; PNG pHYs spliced post-encode (crate encoder writes no density). WebP/BMP/GIF encoders have no standard
density field here → `dpi` with those targets = `UnsupportedRequirement`
(fail loud at pipeline stage; §2.5 verifies written density where present).

### Deferred formats roadmap (post-MVP — spec amendments required before any implementation)

Order: **PDF output** (minimal writer, no parser) → **HEIC/HEIF input** (decoder maturity/security review) → **SVG input** (rasterizer review, on demand) → **PDF input** (parser library + own safety evals, largest). AVIF/TIFF output only on portal-demand evidence. Until promoted by amendment to §§2.2/2.4/2.6 + evals, these remain UnsupportedInputFormat/UnsupportedRequirement — fail loud, never partial.

## 2.5 Verification rules (approved 2027-01-01)

The gate between pipeline candidate bytes and any user-visible "compliant"
file. Verification sees **only** `candidate_bytes + Spec + expected_format` —
never pipeline-computed dimensions, sizes, or qualities (independence is what
makes the check mean anything).

### Report model

```text
VerificationReport { checks: Vec<FieldCheck>, all_pass: bool }
FieldCheck { field: &'static str, required: String, actual: String, passed: bool }
```

One `FieldCheck` per *present* constraint (plus format always); §2.6 renders
these verbatim into the proof table. `all_pass` = every check passed.

### Per-field rules

| Field | Check on re-inspected candidate | Tolerance |
|---|---|---|
| Format | sniffed format (from bytes) == expected target format | exact |
| `max_bytes` | candidate byte length ≤ limit | none |
| `width`/`height` | Exact == · AtMost ≤ · AtLeast ≥ (decoded dimensions) | none |
| `aspect_ratio` | decoded `w/h` vs spec: relative error ≤ **1%** | 1% (integer-rounding allowance) |
| `dpi` | density read back from bytes (JPEG JFIF / PNG pHYs): AtLeast ≥ · Exact == ; required-but-absent = fail | none |

Sniffing = `image` format detection on the candidate bytes; a candidate that
fails to decode → `VerificationFailed::Decode` (encoder-bug guardrail, distinct
from user-input errors). DPI readback uses the crate's metadata surface on the
bytes; if a format's density cannot be read back, DPI+that format is
`UnsupportedRequirement` (§2.4) rather than unverifiable-success.

### Mismatch handling — no retry

Any failed check → candidate discarded, `VerificationFailed::Mismatch(report)`
carrying every check (not just the first failure). **No auto-retry:** the
encoder loop already targeted these constraints; re-rolling would mask bugs.
No final file is written on any verification failure (write step is §2.6, after this gate).

### Worked examples

| Candidate vs Spec | Outcome |
|---|---|
| JPEG, 98,000 B, 200×230 vs `Jpeg · ≤102400 · Exact 200×230` | ✅ all pass → proof table |
| 201×230 vs aspect `0.8696` | ✅ ratio 0.8739, rel. error 0.5% ≤1% (rounding) |
| 200×230 vs aspect `1.0` | ❌ rel. error 13% → `Mismatch{aspect}` |
| 102,401 B vs `≤102400` | ❌ `Mismatch{max_bytes}` — by one byte, still a fail |

## 2.6 Interface contracts (approved 2027-01-01)

### CLI (MVP)

```text
specshape <INPUT> (--to "<requirements>" | --spec <FILE.json>) [--output <PATH>] [--dry-run]
```

- Exactly one of `--to` / `--spec` is required; both or neither → usage error (exit 1).
- `--dry-run` (G2): after usage → spec parse → input probe, prints the input facts line plus the `Understood rules` preview (shared `verify::spec_rows`) and exits 0 writing nothing. Composes with `--to` or `--spec`; with `--output` or repeated → usage error (exit 1). On normal runs the same preview precedes the proof table on stdout and is preserved on stdout when a post-probe stage fails (error itself stays on stderr).
- `--spec` JSON is §2.2 schema v1, e.g.
  `{"schema_version":1,"format":"jpeg","max_bytes":102400,"width":{"mode":"exact","value":200},"height":{"mode":"exact","value":230}}`
  (`format` lowercase enum name; unknown fields rejected, `deny_unknown_fields`).
- **Output naming (parked — resolved):** default is `<input-dir>/<stem>_compliant.<ext>`
  (ext: jpeg→`jpg`, png, webp, bmp, gif); if taken, append `_1`, `_2`, … first free.
  Explicit `--output` is exact: parent must exist and the file must not exist
  (`OutputExists`, no suffix magic on an explicit user path).
- **Write rule:** verified candidate bytes go to a temp file in the output
  directory, then rename into place. Any failure removes the temp; no partial final file ever.

Preview (stdout, before shaping — input facts + understood rules), then proof table (rendered from §2.5 `FieldCheck`s):

```text
vacation.png · PNG · 1.7 MB · 320x240
✓ Understood rules
  Format       JPEG
  Max size     ≤ 100 KB (102400 bytes)
  Width        = 200 px
  Height       = 230 px
<output-path>  (98.0 KB)
  ✓ Format        JPEG          required: JPEG
  ✓ File size     98.0 KB       required: ≤ 100 KB
  ✓ Dimensions    200x230 px    required: 200x230 px
```

Errors go to stderr as `error: <Kind>: <plain-language reason>`.

### Exit codes & error-kind map

| Exit | Meaning | Kinds |
|---|---|---|
| 0 | verified compliant file written | — |
| 1 | usage / spec-source | bad flags, `--to`+`--spec` conflict/missing, unreadable/invalid `--spec` JSON, §2.2 validation errors |
| 2 | input / output filesystem | input missing/unreadable, `UnsupportedInputFormat`, `InputTooLarge`, `InvalidInput`, `OutputExists`, `OutputUnwritable`, `OutputIsInput` |
| 3 | requirement cannot shape | `Conflicting`, `UnparsedClause`, `UnsupportedRequirement`, `ImpossibleConstraint` |
| 4 | verification / internal | `VerificationFailed::{Decode,Mismatch}`, `WriteFailed` |

Precedence: usage → spec parse/validate → input sniff/caps → output preflight → pipeline → verify → write. First applicable category wins; no later stage runs.

### Desktop (Phase 2 design — built at M5, GPUI conditional on WinSDK, §2.1)

| State | Contents / interactions |
|---|---|
| Empty | drop-zone (drag-drop + click select), multiline requirements field, privacy note "🔒 Everything stays on this device" |
| Loaded | preview + original facts (format/size/dimensions); requirements parse preview updates as text changes; Shape button enabled only with file + valid parsed spec |
| Manual settings (04B) | Manual-mode variant: direct controls build the same Spec (manual subsection below); Shape enabled when valid within caps |
| Processing | indeterminate progress, cancel not offered in v1 (work is local+brief; encode loop is bounded §2.4) |
| Success | before/after previews, ✓/✗ checklist, output path + Open-folder action (OS opener; tool itself uploads nothing) |
| Error | banner with the §2.6 plain reason + kind; file/spec stay editable for correction |

Components: GPUI flex/div styling core; community `gpui-component` for text
input/button primitives (exact API pinned at build, Stage 3); native file
picker + OS drag-drop events; checklist rows hand-rendered from `FieldCheck`s.
**Dark mode (parked — resolved): follow system appearance** (light/dark tokens
chosen at startup; no in-app toggle in v1). Full keyboard path; status never color-only.

### Manual settings mode (desktop fallback — approved 2027-01-01)

Mode toggle above the requirements field: **Paste portal rules** (default) |
**Set manually**. Manual mode builds the *same* §2.2 `Spec` — there is no
second pipeline, parser, or verification path.

| Manual field | Control | Supported maximum (hard cap) |
|---|---|---|
| Format | dropdown: JPEG/PNG/WebP/BMP/GIF | §2.4 encode set only |
| Max file size | number + KB/MB unit (§2.2 rule) | ≤ 64 MiB |
| Width / Height | number + mode dropdown (Exact / Max / Min / Any) | ≤ 30,000 px each; canvas ≤ 60 MP |
| Aspect ratio | optional `w:h` text | finite, > 0 (§2.2) |
| DPI | number + mode (At least / Exact) | ≤ 65,535 (JFIF u16 density) |

Rules: values above caps are rejected inline (field error, Shape disabled) —
**never clamped silently**. Switching modes visibly replaces the inactive
source (no mixed half-parsed/half-manual `Spec` in v1). From a parser-error
state, **Try manual settings** opens this mode prefilled with any fields that
did parse. CLI equivalent already exists: `--spec` JSON (no new flags in v1).
Manual and parsed specs both render identically in Spec Preview (§2.6 desktop
table gains a "Manual settings" state; success/error screens unchanged).

## 2.7 Edge cases & non-functional (approved 2027-01-01)

| Case | Specified behavior |
|---|---|
| Truncated/corrupt mid-decode | `InvalidInput` (exit 2); no output, temp removed |
| Zero-dimension header | `InvalidInput` at caps/probe step, before decode |
| Extension lies (PNG named `.jpg`) | sniffed format wins everywhere; output ext from target format |
| Output parent missing/unwritable | `OutputUnwritable` (exit 2) — preflighted before any encode work |
| Explicit output == input (canonical) | `OutputIsInput` (exit 2) — preflight, original untouchable |
| Explicit output exists | `OutputExists` (exit 2); default naming suffixes instead (§2.6) |
| Disk full at final write | temp removed, `WriteFailed` (exit 4), message states not saved |
| Invalid EXIF orientation tag | treated as normal orientation (§2.4 step 3) |
| Animated GIF / CMYK / palette / grayscale | first frame + normalize (§2.4) — already locked, listed here for eval traceability |

Perf budgets (dev machine, Stage 4 measures and records hardware):

| Phase | Budget |
|---|---|
| Parse + validate | ≤100 ms for portal-sized texts |
| Typical phone photo (~4 MB, ~12 MP) decode→search→verify | ≤2 s |
| Worst case at caps (64 MiB / 60 MP) end-to-end CLI | ≤10 s (Stage 1 target) |
| Memory | one working image + one resize buffer at a time; binary-search candidates encoded sequentially and dropped (peak ≈ caps × bytes/px × ~3) |

Determinism: same input bytes + same `Spec` → identical output bytes
(fixed encoder settings, metadata stripped except DPI per §2.4).

## 2.8 Acceptance map & Stage 2 gate (approved 2027-01-01)

| Requirement | Spec § | Planned eval (Stage 4) |
|---|---|---|
| FR-01/02 accept file+text | §2.6 CLI/desktop | `cli-contract` |
| FR-03 extract constraints | §2.2 + §2.3 | `parser-fixtures` (20+), `parser-conflicts` |
| FR-04/05 convert/resize | §2.4 | `pipeline-formats`, `pipeline-dims-table` |
| FR-06 byte target | §2.4 search | `byte-target-lossy`, `byte-target-lossless` |
| FR-07/08 verify + proof | §2.5 + §2.6 | `verification-mismatch`, `cli-contract` snapshots |
| FR-09 never overwrite original | §2.6 naming/write, §2.7 | `safety-malformed` + naming cases |
| FR-10 offline, no AI | §2.4 steps, §2.6 (no network surface) | `safety-malformed` (incl. zero-network audit) |
| FR-11 CLI | §2.6 | `cli-contract` |
| FR-12 desktop | §2.6 desktop | `desktop-smoke` (manual checklist, M5) |
| FR-13 enabled formats | §2.4 table | `pipeline-formats` |
| FR-14–17 PDF/HEIC/batch | §2.2/§2.4 exclusions (conditional) | — until promoted by gate evidence |
| FR-18 manual settings | §2.6 manual mode | desktop-smoke (manual-mode cases, M5) |
| TR-1 safety/caps/no-network | §2.4 caps, §2.6 write rule, §2.7 | `safety-caps`, `safety-malformed` |
| TR-2 single-language Rust pinned | §2.1 D7 lock | build reproducibility in Stage 3/5 |
| TR-3 determinism/bounded/verify | §2.4, §2.5, §2.7 | `verification-mismatch`, determinism case in `pipeline-formats` |
| TR-4 Windows-first/perf | §2.1 probe, §2.7 budgets | `bench`-style timing cases in Stage 4 |
| TR-5 quality gates | this map → Stage 4 | hooks implemented Stage 4 |

Traceability note: TR rows map at parent level - TR-1 covers TR-1.1 to TR-1.6 and TR-3 covers TR-3.1 to TR-3.4 (sub-IDs are implemented/evaluated under their parent row in Stage 4).

Lifecycle flips at this gate: P1–P4 (`project-requirements`, `technical-requirements`,
`app-flow`, `ui-ux-design`) → **Completed in Stage 2**. P5 completes Stage 3,
P6 completes Stage 5 (unchanged). Intent §9 Stage-2 row → Complete.
**Next:** Stage 3 — `agent.md` build instructions.












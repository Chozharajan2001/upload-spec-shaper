# Upload Spec Shaper

> Make any file meet any upload portal's requirements — format, size, dimensions, DPI — automatically, locally, and verifiably.

**Catalog entry:** Idea #09 · Everyday Users · Build-First Pick #1
**Language (locked): Pure Blood only — 100% of the codebase is `.blood`.**
**Format:** CLI (native Blood binary) + desktop app (Blood `ui` library) · WebAssembly build later

---

## Language Rule — Pure Blood

This project is written **only in Blood**. No other language appears in this repository.

| Allowed | Not allowed |
|---|---|
| Blood source (`.blood`) and `package.blood` only | Python, Rust, JavaScript/TypeScript, Go, shell scripts |
| Blood stdlib (`std.*`) | Tauri, Electron, ImageMagick, Ghostscript, external binaries |
| First-party Blood packages (`pkg/image`, `pkg/ui`, `pkg/regex`, `pkg/http`, …) | FFI wrappers around non-Blood libraries written for this project |
| `blood new` / `blood check` / `blood test` / `blood run` toolchain | Build scripts in any other language |

Pure Blood is feasible for this idea because Blood compiles to native code and
WebAssembly, and ships its own libraries: the `image` package (decode / resize /
encode), a native `ui` library, `regex`, `http`/JSON, and compression — all in
the same repository as the compiler ([blood-lang.org](https://blood-lang.org),
[github.com/anomalyco/blood](https://github.com/anomalyco/blood)).

> **A conscious override:** the Friction Catalog advised using Blood only for a
> small experiment branch (pre-alpha, ~19k stars in its first week when the
> catalog was written). The project owner has decided Blood is the *only*
> language for the whole project. The known risks are accepted and tracked
> under [Risks](#risks) below — they change the scope, not the decision.

### Scope consequences of pure Blood (read this first)

Blood's `pkg/image` decodes/encodes PNG, JPEG, GIF, WebP, BMP, QOI, PPM, TGA
and TIFF. It has **no HEIC decoder and no PDF package** today. Therefore:

- **MVP input/output formats:** PNG, JPEG, WebP, BMP, GIF, TIFF (whatever
  `pkg/image` supports with an explicit encoder) — determined at build time by
  probing the pinned Blood version.
- **HEIC:** post-MVP. The catalog demo used a 4MB HEIC; the pure-Blood demo
  uses a 4MB PNG/JPEG instead until a pure-Blood HEIC decoder exists.
- **PDF:** post-MVP stretch goal — a minimal pure-Blood PDF *writer* (embedding
  the shaped JPEG via DCTDecode) is feasible to hand-write in Blood; PDF
  *input* compression-to-target needs a PDF parser and is out until one exists
  in Blood. No Ghostscript, no exceptions to the language rule.

---

## Safety Rules (non-negotiable)

This tool handles passport photos and identity documents. **Complete safety for user data is the product** — not a feature toggle.

1. **No AI model in v1 — and no network.** Extraction is a deterministic pure-Blood parser. There is no model to leak anything, no API key, no TLS. The strongest privacy guarantee is the absence of the risk.
2. **User files never leave the machine.** Images/PDFs are processed locally only. No upload, no telemetry, no cloud fallback.
3. **If an AI extractor is ever added (post-MVP, opt-in only), it must never read user data:** it may receive *only* the requirement text the user pasted — never the image/PDF bytes, filename, or metadata. Requirement text itself can still be sensitive (a pasted portal page), so even that stays local by default.
4. **Model output is untrusted input.** Any future AI-produced \Spec\ must pass the same schema/range validation as parser output and be shown to the user (checkmark table) before any file is written. A model never touches the pipeline directly.
5. **The core never depends on a model.** Parser, pipeline, and verification work identically with AI absent or disabled. AI, if it ever exists, is a replaceable edge adapter — never in the trust path.

---

## The Problem

Upload portals — visa, government, school, insurance, job boards — demand strangely specific files:

- *"Photograph must be JPEG, under 100KB, 200x230 pixels"*
- *"PDF only, max 500KB"* (post-MVP in pure Blood — see above)
- *"Image must be exactly 300x300px, minimum 600 DPI"* (wording varies everywhere)

Ordinary people end up on ad-covered "compress to 20KB" websites (uploading passport photos to strangers), or round-tripping through Paint, guessing quality settings by trial and error. There is a steady stream of one-star GitHub repos, each rebuilding a single passport-photo resizer — demand is proven, a general tool does not exist.

### Evidence

- *"It's super useful for uploading on government websites — they really love limiting uploads."* — Hacker News, 2025 ([source](https://news.ycombinator.com/item?id=43607190))
- *"Is there a .pdf tool which allows compression to a defined file size? Tools like ghostscript can't."* — Hacker News, 2021 ([source](https://news.ycombinator.com/item?id=26325269))
- *"I often needed to turn images into PDFs for forms... Most apps I tried were bloated, required signups, or uploaded files to the cloud."* — Hacker News, 2025 ([source](https://news.ycombinator.com/item?id=44640636))

## Target User

Anyone uploading documents to visa, government, school, or insurance portals — which is eventually everyone. Non-developers first; the CLI is for power users and automation.

## The Solution

Two inputs. One verified output.

1. **The file** — drop in an image (e.g. a 4MB PNG from a camera export)
2. **The requirements** — pasted portal text (*"JPEG under 100KB, 200x230 pixels"*)

Upload Spec Shaper extracts the full constraint set, transforms the file
deterministically until every constraint is met, and proves it with a
checkmark table before writing the output.

```
specshape photo.png --to "JPEG under 100KB 200x230px"
```

```
photo_compliant.jpg  (98 KB)

  ✓ Format        JPEG          required: JPEG
  ✓ File size     98 KB         required: under 100 KB
  ✓ Dimensions    200x230 px    required: 200x230 px
  ✓ Aspect ratio  0.870         required: 200:230
```

## How It Works (all in Blood)

### 1. Constraint extraction — `spec.blood` / `parse.blood`

Requirement text is turned into one structured `Spec` value:

```blood
// sketch — exact syntax settled against the pinned compiler version
struct Spec {
    format: Option<Format>,       // .Jpeg | .Png | .Webp | .Bmp | .Gif
    max_bytes: Option<u64>,       // parsed from "100KB", "500 KB", "2MB", ...
    width: Option<u64>,
    height: Option<u64>,
    aspect_ratio: Option<f64>,
    dpi: Option<u64>,
}
```

MVP extractor: a **deterministic pure-Blood parser** (first-party `regex`
package + unit parsing). Portal wording is highly templated ("must be JPEG,
under 100KB, 200x230 pixels"), so fixtures can cover the long tail honestly,
offline. This keeps the tool 100% local — passport photos never leave the
machine, which is the pitch.

Post-MVP option: a `Live` extractor behind the same Blood effect interface
(`needs { ... }`), calling an LLM over the Blood `http` package and returning
the same `Spec`. Still pure Blood code — but note Blood's TLS is unaudited
(see Risks), so this stays optional and off by default.

> The catalog's "AI delta" was LLM extraction of arbitrary wording. In pure
> Blood MVP, judgment is replaced by a fixture-tested parser; the spec
> interface is designed so an LLM-backed extractor can slot in later without
> touching the pipeline.

### 2. Deterministic pipeline — `pipeline.blood` (Blood `pkg/image` only)

- `image.decode(bytes, caps)` → straight RGBA raster (+ `image.inspect` for
  dimensions/layout before allocating)
- Alpha handling: `image.flatten_rgba(src, 0xffffff)` before JPEG (JPEG has
  no alpha; white is the passport-photo convention)
- Exact size/aspect: `image.crop(...)` for exact dimensions, `image.resize`
  (Lanczos3) / `image.resample(...)` for scaling
- **Recompress-to-target:** binary search quality 1–100 through
  `image.jpeg_encode(src, quality)` (or the target format's encoder) until the
  encoded bytes fit `max_bytes`; if quality alone cannot fit, step the
  longest edge down and retry — never a guessed "quality 70"
- Encode only via the target format's explicit encoder
  (`png_encode`, `jpeg_encode`, `webp_encode`, `bmp_encode`, `gif_encode`, …)

### 3. Verification — `verify.blood`

The produced bytes are re-inspected (`image.inspect` / decode) and every
field of `Spec` is asserted: format, byte length, width, height, aspect
ratio. Output is the checkmark table above; exit code is non-zero if any
constraint cannot be met. If it says ✓, the portal constraints are met —
proven, not promised. This is the catalog's "trust layer": deterministic
transform, verification before belief.

## Scope

### MVP (v1) — pure Blood

- [ ] `blood new` project, compiler version pinned in `package.blood`
- [ ] CLI: `specshape <file> --to "<requirements>"` (+ `--spec <file>` for a saved `Spec`)
- [ ] Deterministic requirement parser → structured `Spec` (schema-checked in Blood)
- [ ] Image path: decode → flatten/crop/resize → binary-search recompression to exact byte target
- [ ] Verification checkmark table on every run; non-zero exit on unmet constraint
- [ ] Desktop wrapper in Blood `ui` (drag-and-drop file + requirements text over the same core) — *no Tauri*
- [ ] Fully offline core: no network calls in MVP

### Post-MVP (still pure Blood, or not at all)

- [ ] Minimal pure-Blood PDF writer (image → PDF, DCTDecode JPEG embedding)
- [ ] Optional LLM extractor via Blood `http` behind an effect interface (off by default)
- [ ] WebAssembly/browser build of the core (Blood compiles to WASM)
- [ ] Batch mode ("shape this folder for this portal")
- [ ] HEIC / PDF input — only if/when pure-Blood decoders exist upstream

### Non-goals

- No cloud processing, accounts, or file storage
- No filters, enhancement, or background editing — spec compliance only
- No portal auto-submit (this tool makes the file; you upload it)
- No non-Blood code, ever, under the language rule above

## Proposed Project Structure (pure Blood)

```
upload-spec-shaper/
├── README.md                 # this file
├── package.blood             # pinned Blood version + deps (image, ui, regex)
├── src/
│   ├── main.blood            # CLI entry: args -> parse -> pipeline -> verify
│   ├── spec.blood            # Spec struct + refinement types (e.g. Quality 1..100)
│   ├── parse.blood           # requirement text -> Spec (deterministic, std/regex)
│   ├── pipeline.blood        # decode/flatten/crop/resize/recompress-to-target
│   ├── verify.blood          # re-inspect output bytes, checkmark table
│   └── ui_app.blood          # Blood ui desktop wrapper (post-CLI milestone)
├── tests/
│   ├── fixtures/requirements/  # 20+ real portal requirement texts
│   ├── fixtures/files/         # sample PNG/JPEG/WebP inputs
│   └── *_test.blood            # blood test: fixtures + property tests
└── docs/
    └── evidence.md           # source links justifying the idea (from the catalog)
```

_Filenames/module layout are adjusted to whatever `blood new` generates for
the pinned version — the rule is the extensions: everything is `.blood`._

### Blood features used on purpose

- **Refinement types** (`where`) — e.g. quality is *only* 1–100, dimensions
  are never zero; invalid values are unrepresentable
- **Typed effects** (`needs` / `provide`) — filesystem/clock in prod, in-memory
  `MemFs` in tests: `blood test` can run the whole pipeline without touching disk
- **Property-based tests** — for any generated image + spec, a successful run
  *always* produces bytes ≤ `max_bytes` at exactly the requested dimensions;
  Blood's test runner shrinks failures to minimal cases
- **`@derive(std.Json)`** — `Spec` JSON in/out for `--spec`, free from the struct

## Build Plan (2 weekends, revised for pure Blood)

### Weekend 1 — Core engine in Blood

- [ ] Install Blood; `blood new upload-spec-shaper`; pin the compiler version
- [ ] `Spec` + parser: collect **20+ real requirement texts** from government/visa
      portals as test fixtures; parser passes every fixture (`blood test`)
- [ ] Image pipeline: `image.decode` → flatten/crop/resize → binary-search
      `jpeg_encode(src, quality)` loop to hit the byte target exactly
- [ ] CLI: `specshape photo.png --to 'JPEG under 100KB 200x230px'` + checkmark table

### Weekend 2 — Verification, desktop, demo

- [ ] Verification pass re-inspecting output bytes; property tests in `blood test`
- [ ] Blood `ui` desktop wrapper: drop file, paste requirements, shaped output
- [ ] Record the README GIF: drop a 4MB PNG, paste "JPEG under 100KB 200x230px",
      receive `photo_compliant.jpg` at 98KB, every constraint green

### Ship checklist

- [ ] `blood test` green incl. all 20+ fixtures and property tests
- [ ] Offline verified (network off, still works — MVP makes no network calls)
- [ ] One-command install/run via the Blood toolchain only
- [ ] README demo GIF as a first-class deliverable — on GitHub, the GIF is the product

## Risks

| Risk | Impact | Mitigation |
|---|---|---|
| Blood is **early pre-alpha**, no backward compatibility before 1.0; ownership checker has known gaps | Breaking changes between releases | Pin compiler version in `package.blood`; budget a rewrite/`blood rewrite` pass per upgrade |
| **Windows 10/11 support is experimental** upstream | The dev machine (Windows) may hit toolchain issues | Prove `blood new` → `blood test` → `blood run` works *before* Weekend 1 is committed; fall back plan is WSL2/Linux for builds — still pure Blood |
| No HEIC decoder, no PDF package in `pkg/image` | Catalog demo (HEIC→PDF) not reproducible as-is | MVP is image-only (PNG/JPEG/WebP/BMP/GIF/TIFF); PDF writer is a post-MVP pure-Blood stretch |
| Blood cryptography/TLS **unaudited — do not use in production** | Optional LLM-over-HTTPS extractor would inherit this | MVP is offline/deterministic; any future `http` extractor is opt-in and labelled |
| `ui` library API is young | Desktop wrapper may slip vs CLI | CLI ships first and is the product; `ui` wrapper is Weekend-2 stretch over the same core |
| Parser covers templated wording only | Exotic portal phrasing may fail to parse | Fails loudly (non-zero exit, "could not parse"), never guesses; fixtures grow with real failures |

## Why This Idea

- **Pure-Blood showcase:** one repo demonstrating systems language range —
  refinement types, typed effects, property tests, a first-party image
  pipeline, and a native UI, with zero glue code in any other language
- **Fastest complete demo in the catalog:** any non-developer understands the
  GIF in one glance (4MB photo in, compliant 98KB photo out, all green)
- **Trust-layer pattern:** deterministic transform + verification before
  belief — the architecture the catalog flags as the strongest portfolio signal
- **Catalog matrix score:** Pain 4 · Evidence 4 · Build 5 · Demo 5 · Gap 3 · **Total 21/25**
  (Build re-estimated for pure Blood in Weekend 1; HEIC/PDF moved post-MVP)

## Open Questions

- KB definition: portals' "100KB" — treat as 1024 bytes (KiB) or 1000? (Default
  for fixtures: 1024, recorded per fixture; verify against one real portal)
- Exact dimensions: crop-to-fit vs letterbox/pad onto white? (Per-fixture test decides)
- If quality 100 still exceeds `max_bytes` at requested dimensions: step down
  dimensions (violates exact-size specs — error) or step down quality first (order matters)
- Windows: native Blood toolchain vs WSL2 — decided by the Weekend-1 install probe

---

*Source: The Friction Catalog (Dec 2026), Idea #09 — "Upload Spec Shaper — make this file meet this form's requirements." Evidence links checked 2026-12-28 in the original research. Language decision (pure Blood) by project owner, overriding the catalog's experiment-only Blood note.*

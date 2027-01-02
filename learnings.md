# Learnings — Upload Spec Shaper (read-later lesson journal)

> **How to use:** I keep developing fast in chat; you read this later to actually learn.
> Updated **every conversation/build step** (rule: AGENTS.md §5.6). Skim the headings
> first, then read the lesson for the milestone you're curious about.
> Last updated: 2027-01-02 · Current milestone: M5 entry gate built (SDK cleared, GPUI hello compiles) · Next: full screens on feat/m5-desktop

**Working agreement (2027-01-02):** We build fast in chat. Every build/conversation also maintains
(1) this journal — the matching lesson appended on the same branch/PR; and (2) Git properly —
branch per milestone, small conventional commits with hooks green, push, PR to `main`.
The owner reads lessons later at their own pace; chat itself stays quick and focused on building.

## Index

| Lesson | Topic | Status |
|---|---|---|
| 0 | Whole project from zero: problem, flow, words, tech-and-why, planning stages | ✅ 2027-01-02 |
| M2 | How resizing, cropping and compression-to-exact-size actually work | ✅ 2027-01-02 |
| M3 | Verification, proof tables, exit codes, writing files safely | ✅ 2027-01-02 |
| M4 | Shipping: release builds, demo GIF, checksums | ✅ 2027-01-02 |
| M5 | Desktop window (GPUI): events, state, manual mode UI | 🔄 In progress — entry gate done 2027-01-02 |
| M6 | PDF/HEIC promotions (deferred formats) | ⏳ |

---

## Lesson 0 — The project from zero (2027-01-02)

### The problem in one picture
You apply for a visa. The website says *"JPEG, under 100KB, 200×230 pixels."*
Your phone photo is 4 MB / 4032×3024. Today: sketchy compressor websites
(your passport photo goes to strangers!), Paint guesswork, rejected uploads, retry.
**Our app:** photo + portal rules in → compliant file + proof out. All on your own machine.

### The flow (4 steps, 4 words to learn)
1. **Understand** — Requirement text → **Spec** (structured checklist: format, max bytes, width, height, aspect, DPI)
2. **Fix** — the **pipeline** converts/resizes/compresses the photo to fit the Spec
3. **Check** — **verification** re-opens the result and confirms every rule, or refuses it
4. **Deliver** — new file + ✓ proof table. Original never touched.
Fallback: **Manual Settings** — if the text can't be parsed confidently, you set the values directly (same `Spec`, hard caps). CLI equivalent: `--spec` JSON.

### Glossary (used everywhere in this project)
| Word | Meaning |
|---|---|
| Portal | The website demanding the upload (visa/govt/school/insurance) |
| Requirement text | The portal's sentence, e.g. *"JPEG under 100KB, 200x230 pixels"* |
| Spec | That sentence translated into a checklist the computer can obey |
| Parser | The translator: text in → `Spec` out. Deterministic rules, **not AI** |
| Pipeline | The hands: decode → resize/crop → recompress photo |
| Verification | The checker: re-inspects output bytes vs every rule before delivery |
| Crate | A Rust package/library (our app is a crate; `image` is a crate we borrow) |
| Fixture | A test case pair: input + known correct expected output |
| Hook | Automatic check at commit time (fmt/clippy/test must pass) |
| Branch / PR | Parallel draft of work / its review page on GitHub before merging to `main` |

### What M1 built (and didn't)
- ✅ `spec.rs` — the checklist form + validation ("size can't be 0", "aspect must be positive"…)
- ✅ `parse.rs` — the translator: format words (`jpg`→JPEG), sizes (`under 100KB` → 102,400 bytes;
  KB = 1024 here), dimension pairs (`200x230` = exact), aspect (`4:3`), DPI (`minimum 300` → at-least).
  Anything it can't place → loud named error, never a silent guess. **Worked example:**
  `"JPEG under 100KB, 200x230 pixels"` → `{format: Jpeg, max_bytes: 102400, width: Exact(200), height: Exact(230)}`
- ✅ 26 fixtures + conflict suites + property tests (20 tests, all passing)
- ❌ Not yet: photo fixing (M2), checker + real CLI (M3). Running the binary today prints
  "not implemented yet" on purpose — honest stub, per plan.

### Tech and why (one line each)
- **Rust** — fast, safe single-binary language; prevents whole bug classes; employable skill.
- **Cargo** — Rust's builder + package manager: downloads libraries, compiles, runs tests.
- **`image` crate** — ready-made photo open/resize/save toolbox (writing JPEG from scratch = months). Used from M2.
- **Git branches/PRs** — parallel drafts + review pages; `main` stays clean; history shows *what changed and proof*.
- **GitHub repo** — the online home: `github.com/Chozharajan2001/upload-spec-shaper`.
- **Tests/fixtures** — exam papers with answer keys, re-run automatically forever.
- **GPUI** (M5) — the Zed editor team's Rust UI library; best-looking desktop path for us.

### Why we planned in stages (docs before code)
Intent (why/for whom) → Spec (exact behavior) → Implementation plan (build order) →
Agent.md (builder instructions) → Build + tests per milestone → Deploy. Blueprint before
bricks: every decision (Rust, no-AI, image-only MVP, PDF deferred) made once, written
down, traced — so mid-build we execute instead of re-arguing.

### Safety choices (and why no AI)
Portal texts are a finite set of patterns — rules parse them deterministically (same input →
same output, offline, free, auditable). An AI could silently misread `100KB`, needs network
(breaks "fully local"), and costs money. Future AI (only post-MVP, only if evidence demands)
would see *pasted text only — never your photo* — and its output would be validated like any parse.

### Try it yourself (in `PROJECT/`)
```text
cargo test     # 20 tests pass (first build ~2 min, then seconds)
cargo run -- photo.jpg --to "JPEG under 100KB 200x230px"   # today: stub message until M3
```

### Check your understanding
Portal says *"JPG, max 50KB, 100x100"* — what 3 values land in the `Spec`?
(format · max_bytes = ? · width/height = ?) — answer in chat next time, or skim M1 code:
`src/spec.rs` (checklist), `src/parse.rs` (translator), `evals/parser/` (exam papers).


## Lesson M2 — Pipeline: decoding, sizing, compressing (2027-01-02)

### The concept in one breath
The pipeline takes raw file bytes + a `Spec` checklist and returns *candidate* bytes:
sniff the real format → enforce safety caps → decode → fix phone-photo orientation →
strip private metadata → crop/scale to target dimensions → encode, searching quality
until the byte limit fits. It writes **no file** — verification (M3) guards delivery.

### Five ideas worth remembering
1. **Caps before decode.** A hostile 1GB "image" header must be rejected from its
   header (64 MiB / 60 MP / 30,000px) before allocating pixels — safety first.
2. **Crop vs scale are different operations.** Scale changes size; crop cuts edges.
   Exact 200×230 from 400×200 = center-crop to squares-ish aspect, *then* scale.
   Max-only constraints = scale down only, aspect preserved. AtLeast = scale up allowed.
3. **Compression search.** JPEG: binary-search quality 1–100 for the best fit under
   the byte limit (~7 tries). Lossless formats (PNG/BMP/GIF/WebP in our crate version!):
   encode once; if too big, shrink dimensions ×0.9 and retry — unless dimensions are
   Exact, then honest failure (`ImpossibleConstraint`), never a wrong-size file.
4. **Metadata is stripped, DPI is re-applied.** GPS/EXIF from your photo never reaches
   output; requested DPI is written fresh (JPEG JFIF density, PNG pHYs chunk we splice in).
5. **Orientation lives in metadata.** Phone photos often store pixels sideways + an
   EXIF flag saying "rotate me" — the pipeline applies it before measuring anything.

### Files (M2)
- `src/pipeline.rs` — caps, sniff, decode+orient, dimension solver, encode search, PNG pHYs splice (with CRC32)
- `src/error.rs` — new `PipelineError` kinds (part of the shared error enum)
- `tests/common/` + `pipeline_formats` / `pipeline_dims` / `byte_target` — synthetic-image exam papers

### Debugging story (real, from this build)
Three bugs taught the lesson: a solver floor initialized at 1.0 made *every* downscale
"impossible"; my JFIF test read density at the wrong byte offset (version bytes ≠ density);
and PDF bytes needed an explicit sniff branch. Each was caught by a failing test first —
that's the test-first loop working as intended.

### Try it
```text
cargo test --test pipeline_dims   # 7 dimension-solve cases
cargo test --test byte_target     # 5 compression cases
cargo test                        # full suite: 44 tests
```

### Check your understanding
Source is 400×200. Rule: *width exactly 100, height at most 100* (no aspect given).
What are the output dimensions — and which case in the solver table decides it?


## Lesson M3 — Verification, proof table, exit codes, safe writing (2027-01-02)

### The concept in one breath
M2 produces a *candidate* photo. M3 is the quality gate + the usable command:
**verify independently** (re-open the candidate bytes and check every rule fresh),
then **write atomically** (temp file, then rename — a crash never leaves half a file),
and report the outcome two ways at once: a human proof table on stdout and a
machine exit code (0 ok · 1 usage · 2 input/output · 3 requirement impossible · 4 verification/internal).

### Five ideas worth remembering
1. **Independence is the point.** Verification receives only bytes + Spec + expected
   format — never the pipeline's own claimed dimensions. A checker that trusts the
   worker proves nothing; ours caught mismatches in tests by design.
2. **Exit codes are an API.** Scripts (and future GUI) branch on 0/1/2/3/4, not on
   parsing English sentences. Error *kinds* (`UnparsedClause`, `ImpossibleConstraint`…)
   are the stable vocabulary; wording can improve without breaking callers.
3. **Preflight before expensive work.** Output-exists / output-is-input / unwritable-dir
   are checked *before* transforming, so failures are instant and originals stay untouched.
4. **Temp-then-rename = atomic delivery.** Readers either see the old state or the complete
   new file — never half of it. Default naming suffixes (`_1`, `_2`) instead of overwriting.
5. **Testable CLI shape.** `run_args(...) -> CliOutcome{code, stdout, stderr}` lets tests
   drive the exact user flow in-process (temp dirs, exit codes, proof snapshots) with no shell.

### Files (M3)
- `src/verify.rs` — sniff vs expected, byte/dimension/aspect(≤1%)/DPI readback, full report, no retry
- `src/output.rs` — naming/preflight + temp-then-rename write
- `src/cli.rs` — args, `--to`/`--spec` (serde JSON), precedence, proof rendering, exit map
- `src/error.rs` — `VerificationError` + `OutputError` joined the shared error enum

### Try it
```text
cargo run -- photo.png --to "JPEG under 100KB 200x230px"  # now real: writes photo_compliant.jpg + proof table
cargo test --test cli_contract                             # 10 end-to-end cases
cargo test                                                 # full suite: 67 tests
```

### Check your understanding
The pipeline returns a candidate that is 102,401 bytes but the Spec says ≤102,400.
Which exit code should the CLI return, and does any output file get written? Why is
"try compressing again" *not* the verifier's job?


## Lesson M4 — Shipping v0.1: release builds, smoke tests, demo, tags (2027-01-02)

### The concept in one breath
M3 proved the code works under `cargo run` (a *dev* build). Shipping means proving the
**actual released binary** works: clean-build with optimizations (`--release`), copy the
artifact to a stable path, checksum it, smoke-test *that file itself*, record a short
demo from its real output, then tag the merged commit and publish a GitHub Release.

### Five ideas worth remembering
1. **Dev ≠ release.** Debug builds are slow and forgiving; release builds optimize and
   would expose different timing/memory behavior. Always smoke-test the shipped artifact.
2. **Clean build = reproducibility.** Wiping `build/cargo` and rebuilding from scratch
   proves no stale-cache illusions (we hit exactly that trap in M1).
3. **Smoke test = tiny real-world rehearsal.** Five runs: `--to` ok · `--spec` ok ·
   `--help` · missing file (exit 2) · unparsable rules (exit 3). Harness bugs (shell
   quoting, BOM'd JSON) appeared here, not in the app — test the tester too.
4. **Demo from real stdout.** The GIF frames render the smoke run's actual output text,
   so the marketing asset can never drift from reality. ≤10s budget, ~6s used.
5. **Tag after merge, on `main`.** Tags name immutable shipped states; branch commits
   are working drafts. Checksums let users verify their download is the bytes we built.

### Files (M4)
- `PROJECT/build/specshape.exe` + `SHA256SUMS.txt` (git-ignored artifacts; uploaded to the Release)
- `docs/demo.gif` (in-repo, embedded in README) · `CHANGELOG.md` (v0.1.0 entry) · README truth-up

### Try it
```text
cargo build --release
build\specshape.exe --help
build\specshape.exe photo.png --to "JPEG under 100KB 200x230px"
```

### Check your understanding
Why smoke-test the copied `build/specshape.exe` instead of just trusting
`cargo run`? What breaks if the demo GIF were recorded from a dev build instead?


## Lesson M5 (entry) — Windows SDK gate + first GPUI window (2027-01-02)

### The concept in one breath
M1-M4 need no GPU or window system, so they built anywhere. A desktop app using
GPUI must compile *shader code* (tiny GPU programs) at build time via Microsoft's
`fxc.exe` — part of the Windows SDK. Without the SDK, GPUI failed before compiling
(`Failed to find the Windows SDK`); with it (winget `Microsoft.WindowsSDK.10.0.26100`),
the same hello window compiles. Prerequisite first, UI second — the gate pattern again.

### Five ideas worth remembering
1. **Build prerequisites are part of the milestone**, not setup trivia: SDK install is
   scheduled, verified (`fxc.exe` + `kernel32.Lib` present), and only then is GPUI trusted.
2. **Pin fast-moving deps.** GPUI is pre-1.0 and resolved 644 packages — `Cargo.lock`
   is the difference between "compiles today" and "compiles next year".
3. **Hello window first.** One proven window (title, centered bounds, one text element)
   de-risks framework + SDK + linker in minutes, before any real screens exist.
4. **Same core, new shell.** The desktop bin will call pipeline/verify/output unchanged —
   UI work adds *presentation*, never duplicate business logic.
5. **Fallbacks are decided before they're needed.** If GPUI had failed post-SDK, the
   pre-agreed move was egui/iced by spec amendment — no panic-pivot mid-build.

### Files (M5 entry)
- `src/bin/desktop.rs` — `specshape-desktop` hello window (900x620, centered)
- `Cargo.toml`/`Cargo.lock` — `gpui`/`gpui_platform` **0.3.0** pinned
- Machine prerequisite: Windows SDK 10.0.26100 (not in repo; documented in spec §2.1)

### Try it
```text
cargo check --bin specshape-desktop   # first GPUI build: minutes; incremental after
cargo run --bin specshape-desktop     # opens the hello window (full screens next)
```

### Check your understanding
Why did the CLI (M1-M4) build fine on this machine while GPUI didn't?
(Professor hint: which step needs a Microsoft tool the CLI never invokes?)

*Append new lessons below as milestones complete. Keep each lesson skimmable:
concept → why → files → commands → one check question (AGENTS.md §5.6).*

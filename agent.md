# Agent.md — Build Instructions (Stage 3)

> **Stage 3 of 5 · BUILD** · Inputs: [spec.md](spec.md) (design of record) ·
> [plan/implementation-plan.md](plan/implementation-plan.md) (what/when/gates) ·
> [AGENTS.md](AGENTS.md) (behavior/safety, always in force — not duplicated here).
> This file is the Stage 3 gate artifact: approved **before** any code. It settles
> layout, pins, commands, and DoD so M1–M4 implementation needs no new decisions.

## 1. Toolchain & dependency pins (locked)

| Item | Pin / choice |
|---|---|
| Rust | `1.100.1` (installed stable) via `rust-toolchain.toml` (`channel = "stable-x86_64-pc-windows-gnu"`; bare `1.100.1` resolves to the MSVC toolchain whose linker is absent here, and version+triple is rejected in the file) |
| Runtime deps | **only** `image = { version = "0.25.10", default-features = false, features = ["jpeg","png","gif","webp","bmp","tiff","pnm"] }` + `serde`/`serde_json` (CLI `--spec` JSON, §2.6) |
| Error handling | std-only custom error enum(s) in `src/error.rs` — no `anyhow`/`thiserror` |
| Dev deps | `proptest = "1"` (property tests; fixture harness uses runtime `serde_json`) — dev-only, never in release binary path |
| GPUI (M5 only) | `gpui`/`gpui_platform 0.3.0` attempted in probe; final rev pinned at M5 entry **after** Windows SDK install (spec §2.1). Not a dependency before M5. |
| Lockfile | `Cargo.lock` committed at M1; version bumps only with full eval re-run |

## 2. Repository layout (created in M1, in this order)

```text
PROJECT/
├── Cargo.toml               # package upload-spec-shaper; [[bin]] name = "specshape"
├── Cargo.lock
├── rust-toolchain.toml
├── .cargo/config.toml       # [build] target-dir = "build/cargo"
├── .githooks/pre-commit     # fmt --check + clippy -D warnings + cargo test
├── src/
│   ├── main.rs              # thin entry: args -> cli::run -> process exit code
│   ├── lib.rs               # pub mods only, no logic
│   ├── spec.rs              # §2.2 types (OutputFormat, DimConstraint, DpiConstraint, Spec) + validate()
│   ├── parse.rs             # §2.3 hand-written scanner + parse error kinds
│   ├── pipeline.rs          # §2.4 caps/sniff/orient/normalize/dimension-solve/encode-search
│   ├── verify.rs            # §2.5 independent re-inspection + VerificationReport
│   ├── output.rs            # §2.6 naming, preflight, temp-then-rename write
│   ├── cli.rs               # §2.6 flags, precedence, proof rendering, exit-code map
│   └── error.rs             # every § named error kind + Display wording (templates §2.6)
├── tests/                   # integration harnesses, one file per eval suite (§5 below)
├── evals/                   # fixture corpus data (Stage 4 grows it; M1 scaffolds parser/)
│   └── parser/              # NNN-name.txt (requirement text) + NNN-name.json (expected Spec or error kind)
└── build/                   # cargo target redirected here; release artifact copied here at M4
```

Module dependency direction (no cycles): `cli → {parse, pipeline, verify, output} → spec/error`.
Only `cli` touches process args/exit codes; only `pipeline` touches image decode/encode;
only `verify` re-decodes candidate bytes.

## 3. Commands (exact forms)

One-time per clone: `git config core.hooksPath .githooks`

| Purpose | Command |
|---|---|
| Format check / apply | `cargo fmt --all -- --check` / `cargo fmt --all` |
| Lint (warnings = errors) | `cargo clippy --all-targets -- -D warnings` |
| All tests | `cargo test` |
| One suite | `cargo test --test parser_fixtures` (names in §5) |
| Run dev CLI | `cargo run -- <INPUT> --to "<requirements>"` (add `--spec FILE.json` / `--output PATH` per §2.6) |
| Release build (M4) | `cargo build --release` → artifact `build/cargo/release/specshape(.exe)`, copied to `build/` root |

No other build entry points. No shell wrappers around cargo in the app path;
`.githooks/pre-commit` is dev tooling only (not shipped code) and simply runs the
three commands above — where `sh` is unavailable (plain Windows), run them manually.

## 4. Coding rules (project-specific, on top of AGENTS.md)

1. **No panic paths on user data.** No `unwrap`/`expect`/indexing on anything derived
   from input bytes, filenames, parsed numbers, or `--spec` JSON. `unwrap` allowed in
   tests only, and for compile-time invariants with a comment saying why it cannot fail.
2. **Caps before allocation** (pipeline entry, §2.4): stat size → header dimensions →
   decode. Every cap constant lives once at the top of `pipeline.rs`.
3. **Determinism:** fixed encoder settings as named consts; no timestamps/randomness;
   check-order is fixed (format → bytes → width → height → aspect → DPI); hash iteration
   order must never reach output bytes or report ordering.
4. **Errors are data:** every failure is a named `error.rs` variant from the spec
   tables (§§2.2–2.7); `cli.rs` alone maps variant → exit code (§2.6 map). No ad-hoc
   `eprintln!` strings outside `cli.rs`.
5. **Metadata hygiene:** output is encoded from pixels only — source EXIF/GPS/comments
   never copied (DPI re-applied explicitly per §2.4).
6. **Simplicity:** runtime deps = `image` + std (§1). A new dep needs a spec amendment.
7. **Safety invariants** (AGENTS.md §5.2 restated as code rules): no network APIs imported
   anywhere; no AI/model calls; candidate bytes verified (§2.5) before `output.rs` renames
   anything final; original input path is read-only by construction (output path ≠ input path enforced preflight).

## 5. Test/eval wiring (Stage 4 suites, built incrementally M1–M3)

| Suite file (`tests/…`) | Milestone | Harness contract |
|---|---|---|
| `parser_fixtures.rs` | M1 | reads `evals/parser/NNN-*` pairs; asserts Spec equality or error kind |
| `parser_conflicts.rs` | M1 | duplicate/conflict/unsupported/leftover cases from §2.3 |
| `pipeline_formats.rs`, `pipeline_dims.rs` | M2 | generated small images per format/dimension-solve row; determinism case |
| `byte_target.rs` | M2 | lossy + lossless suites; `ImpossibleConstraint` honesty |
| `verification.rs` | M3 | mismatch matrix from §2.5 worked examples |
| `safety.rs` | M3 | malformed/truncated/zero-dim/caps corpus (§2.7) |
| `cli_contract.rs` | M3 | exit-code table, naming/suffixing, proof snapshots, precedence |

Property tests (`proptest`, dev-only): generated small `Spec`s + generated tiny images
(≤64px sides) assert the core invariant — *if shaping succeeds, verification passes 100%* —
plus parse→validate round-trip safety (never panics on random text inputs).

Fixture format (`evals/parser/`): `<NNN>-<name>.txt` holds requirement text verbatim;
`<NNN>-<name>.json` holds `{"expect": {"spec": {...}}}` or `{"expect": {"error": "<Kind>"}}`
using §2.2 JSON field names/modes. Numbering is append-only.

## 6. Per-milestone Definition of Done

- **M1:** §5 parser suites green; §2.2 validation errors each covered; scanner has no
  regex/new dep; corpus scaffold committed (≥20 cases across §2.3 categories).
- **M2:** §5 pipeline/byte suites green; caps proven pre-decode; slim-features build
  (no default features) recorded; typical-photo timing ≤2s noted in harness output.
- **M3:** §5 verification/safety/cli suites green; hooks pass on a clean tree;
  exit-code snapshot tests for every §2.6 row; zero-network audit = `cargo tree` shows
  no network crates beyond `image`'s transitive set (recorded in commit body).
- **M4:** release build from clean `target` (`build/cargo` wiped) succeeds; README
  commands executed verbatim by a fresh shell; demo GIF recorded from release binary;
  `v0.1.0` annotated tag + checksums in `build/` (publication itself is Stage 5/P6).
- **M5 (entry gate, not yet executable detail):** install Windows SDK → GPUI hello
  compile → pin rev → *only then* UI work per spec §2.6 + wireframe Screens 02–07/04B;
  if GPUI still fails post-SDK, stop for spec-amendment fallback decision (egui/iced).

## 7. Git workflow (branching · commits · PRs · push · GitHub)

Solo-friendly trunk workflow — `main` is always releasable and protected from rewrites; solo-hybrid PR use (see 7.3).

### 7.1 Branches

- `main` — protected against force-push/deletion (§7.4). Small fix/docs commits may land directly (conventional + hooks green); milestone/major/risky work must use a topic branch + PR.
- Topic branches from `main`: `feat/<slug>`, `fix/<slug>`, `docs/<slug>`, `test/<slug>`, `chore/<slug>`
  (e.g. `feat/m1-parser`, `docs/stage-3-plan-and-agent`). One concern per branch/PR.
- Delete local + remote branch after squash-merge; pull `main` before next branch.
- Release tags (`v0.1.0` at M4) are annotated tags on `main` only.

### 7.2 Commits

- Small, logical, conventional: `feat(parser): …`, `feat(pipeline): …`, `feat(verify): …`,
  `feat(cli): …`, `feat(desktop): …`, `fix(cli): …`, `test: …`, `docs: …`, `chore: …`.
- Docs and code commits separate. Message traces to milestone/spec section.
- No commit with red hooks (fmt/clippy/test, §3); hooks setup is one-time per clone.

### 7.3 Pull requests (milestone/major work; solo-hybrid)

0. Small fix/docs only? Direct-to-`main` commit is allowed (§7.1) — hooks green, atomic, conventional message. Anything milestone-sized or risky: continue below.`n1. `git checkout -b <type>/<slug> main` → commits (§7.2) → `git push -u origin <branch>`.
2. `gh pr create --base main` — title = commit-style summary; body must contain
   **Summary · Spec/milestone refs · Verification** (exact fmt/clippy/test/eval results) **· Risks/rollback**.
3. Gate PRs (stage-gate docs) additionally need explicit user approval before merge.
4. Merge: **squash** into `main` (keeps history readable), then delete branch (local + remote).
5. No force-push to `main` or shared branches; fix by new commits on the PR branch.

### 7.4 GitHub remote (created at Stage-3 setup)

- Repo: `Chozharajan2001/upload-spec-shaper` — **public** (portfolio), description set,
  default branch `main`.
- `main` protection: force-push + deletion forbidden, admins not enforced. PRs are
  **convention for milestone/risky work** (solo maintainer merges own PRs after checks;
  0 approvals), not a hard server gate, so small direct commits stay unblocked.
  Required status checks are added only when CI exists (Stage 5); until then the local
  hooks (§3) are the gate and PR bodies must paste their results.
- Releases (M4+): annotated tag + GitHub Release with `PROJECT/build/` artifacts and
  SHA-256 checksums (P6/Stage 5 owns publication detail).

### 7.5 Amendments

Amendments to this file require the same gate as code: edit → verify commands still
match reality → branch + PR referencing the milestone.## 8. Explicit non-goals for the build stage

No code in Stage 3 until this file is approved at the Stage-3 gate · no PDF/HEIC/SVG work
(deferred roadmap, intent §6) · no GPUI code before the M5 SDK gate · no deploy/release
automation beyond M4's local artifact (Stage 5/P6) · no `README.md` usage claims until M4 makes them true.






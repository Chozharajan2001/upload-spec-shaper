# Deployment / Build Plan — Upload Spec Shaper

> **Stage 1 · PLAN** · Parent: [intent.md](intent.md) · Status: ✅ Direction approved Stage 1 (Step 1.6) — completion in Stage 5
> Lifecycle: Started Stage 1 (Plan, outline only) · Completed Stage 5 (Deploy & Support — actual packaging/release/support)
> Outline only. The full deploy & support stage (Stage 5) happens **later**, after build+test.
> Most specifics are gated on **D7 language choice** (intent.md §7).

## Build plan (intent level)

| Aspect | Intent |
|---|---|
| Build location | All artifacts under `PROJECT/build/` (workspace rule in intent.md) |
| Build entry | Rust toolchain only (cargo build / check / test) — no shell-script wrappers, no external binaries |
| Version pinning | `rustc/cargo 1.100.1`; `image 0.25.10` probe-resolved (final Cargo.lock in Stage 3); GPUI `0.3.0` attempted, final rev at M5 after WinSDK — reproducible builds |
| Artifacts v1 | Single CLI binary (working name `specshape`) — copy-and-run, no installer, no admin rights |
| Artifacts Phase 2 | Desktop app bundle (GPUI; conditional on Windows SDK prerequisite, spec §2.1) alongside the same CLI binary |
| Platform priority | Windows first (dev machine); macOS/Linux via same codebase as stretch |

## Release plan (Stage 5, later)

- Semantic version tag `v0.1.0` for first CLI release; `CHANGELOG.md` from day one
- GitHub Release assets: CLI binary (+ desktop app when M5 lands), SHA-256 checksums
- README is the install page: one-command build/run + the 10-second demo GIF
- Code-signing/notarization: evaluate at Stage 5 (likely deferred for v0.1 — documented honestly in README if unsigned)

## Pre-release verification gate

No release unless: Stage-4 evals green (fixtures, property, safety sets) →
build from clean checkout → smoke-test the exact shipped binary on the
requirement→compliant-file loop → demo GIF recorded from the shipped binary.

## Support plan (Stage 5, later — placeholder intent)

- Issues via GitHub; unsupported-format and unparsable-requirement reports are
  first-class — they grow the fixture corpus
- Security reports: private disclosure path documented at Stage 5 (this tool
  handles identity documents; treat reports seriously)
- No telemetry/update-checks in v1 — support is pull-based only (fits TR-1.1)

## Deferred decisions (Stage 5)

- **Deferred formats roadmap (intent §6):** PDF output → HEIC input → SVG → PDF input. Support tracks unsupported-format requests as promotion evidence; each format ships as its own release (own changelog entry, no bundle with unrelated features).

Packaging format per OS · signing · auto-update (default: none) · support SLA/roadmap page





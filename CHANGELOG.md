# Changelog

## v0.1.0 — 2027-01-02

First usable CLI release (Stages 1–3 core).

### Added
- Deterministic requirement parser: pasted portal text → validated `Spec` (format, max size, dimensions, aspect, DPI), fail-loud on conflicts/unknown clauses — no AI.
- Transform pipeline: sniff/caps-checked decode, EXIF orientation, metadata stripping, crop/scale dimension solving, bounded encode search (JPEG quality search; lossless scale steps), DPI writing (JPEG JFIF, PNG pHYs).
- Independent verification with per-field proof report (aspect tolerance 1%, no retry on mismatch).
- CLI per spec §2.6: `--to`/`--spec`/`--output`, proof table, exit codes 0–4, never-overwrite output naming, atomic temp-then-rename writes.
- Formats: decode JPEG/PNG/WebP/GIF(first frame)/BMP/TIFF/PNM; encode JPEG/PNG/WebP/BMP/GIF.

### Known limitations
- No desktop app yet (GPUI, Phase 2/M5 — requires Windows SDK prerequisite).
- PDF/HEIC/SVG/AVIF deliberately unsupported in v1 (deferred roadmap, intent §6): fail loud as unsupported.
- Windows x86_64 binary for v0.1.0; unsigned (no code-signing yet).

# Intent — Upload Spec Shaper

> **Stage 1 of 5 · PLAN — COMPLETE ✅ (2026-12-31)**
> Lifecycle: Started & completed Stage 1 (Plan — this gate) · Decision log (§7) appended in later stages when decisions change
> `intent.md` (this file) → `spec.md` (design) → `agent.md` (build) → evals/hooks (test) → deploy & support (later)
>
> ✅ **Stage gate passed 2026-12-31:** §§1–9 + plan docs (as drafts) approved — Stage 2 (`spec.md`) may now start.

This file answers **why this project exists, for whom, and what "done" means** —
before any design or code. It intentionally does *not* lock implementation
details; those belong in `spec.md`, and build instructions in `agent.md`.

**Project:** `#09 Upload Spec Shaper` — from *The Friction Catalog* (Dec 2026),
"make this file meet this form's requirements."
**One-line intent:** Let any person turn a photo/document they already have into
a file that a strict upload portal will accept — locally, privately, and with
proof that every requirement is met.

---

## Workspace layout (applies to all stages)

```
UPLOAD_SPEC_SHAPER/            <- workspace root: OUR working files only
├── friction_catalog.txt          research text extracted for planning (not shipped)
└── PROJECT/                      <- the actual project — everything deliverable lives here
    ├── plan/                     Stage 1 documents (this folder)
    │   ├── intent.md             why / principles / success / gate (this file)
    │   ├── project-requirements.md
    │   ├── technical-requirements.md
    │   ├── app-flow.md
    │   ├── ui-ux-design.md
    │   ├── implementation-plan.md
    │   └── deployment-build-plan.md
    ├── spec.md                   Stage 2 (later, after this gate)
    ├── agent.md                  Stage 3 (later)
    ├── evals/                    Stage 4 (later)
    ├── README.md                 public project doc
    ├── AGENTS.md                 working instructions for any coding agent
    ├── screen-outline-spec.html  Stage 2.5 visual spec (print-ready, draft)
    ├── src/ …                    code (created in build stage)
    └── build/                    build outputs live here
```

Rule: **code, project docs, tests, and build artifacts go inside `PROJECT/`.
Tools and working files used *by us* (research extracts, scratch scripts) stay
outside `PROJECT/` at the workspace root and never ship with the project.**

---

## 1. The problem we are solving

Visa, government, school, insurance, and job portals demand oddly specific uploads:

- *"Photograph must be JPEG, under 100KB, 200x230 pixels"*
- *"PDF only, max 500KB"*
- *"Image must be exactly 300x300px, minimum 600 DPI"* (every portal words it differently)

Today people cope by using ad-covered "compress to 20KB" websites — uploading
passport photos to strangers — or by round-tripping through Paint and guessing
quality settings until a portal stops rejecting them. The result is wasted time,
rejected submissions, and a real privacy risk with identity documents.

Evidence (from the catalog research, URLs verified 2026-12-28):

- *"It's super useful for uploading on government websites — they really love limiting uploads."* — Hacker News, 2025 (https://news.ycombinator.com/item?id=43607190)
- *"Is there a .pdf tool which allows compression to a defined file size? Tools like ghostscript can't."* — Hacker News, 2021 (https://news.ycombinator.com/item?id=26325269)
- *"I often needed to turn images into PDFs for forms... Most apps I tried were bloated, required signups, or uploaded files to the cloud."* — Hacker News, 2025 (https://news.ycombinator.com/item?id=44640636)

### Main pain, in order

1. **Blocked submission** — portal wording is strict and inconsistent, so uploads get rejected and people guess settings by trial and error.
2. **Privacy risk** — the common workaround (unknown compressor websites) asks people to upload identity documents to strangers.
3. **Wasted time** — repeat round-trips through Paint/compressors for every portal, every application.

## 2. Who this is for

One-sentence version: **everyday people with a deadline and a rejection-prone
upload portal** — plus the repeat users who fight the same portals monthly.

### Segment A — Deadline applicant (primary)
- **Who:** adult applying for a visa, government service, job, or insurance claim.
- **Pain moment:** submission deadline; portal rejects the photo/file
  ("must be JPEG under 100KB, 200x230px") minutes before the deadline.
- **Today:** ad-covered compressor sites (uploads passport photo to strangers),
  WhatsApp-to-self then Paint, or a paid photo studio.
- **Stakes:** missed trip/application; identity document exposed to a random website.
- **Assumes:** file already exists on their device (usually a multi-MB phone photo);
  requirement text can be copied/pasted; low tolerance for learning a new tool under stress.

### Segment B — Parent/caregiver, repeat forms (primary)
- **Who:** parent filing school, medical, sports-permission, or activity forms per child, per year.
- **Pain moment:** same child data re-entered every term, each portal demanding a different format/size.
- **Today:** hunts old files, redoes the photo in Paint, re-uploads to each portal separately.
- **Stakes:** repeated evening admin; children's documents scattered across sketchy upload sites.

### Segment C — Solo professional / small office, repeat uploads (secondary)
- **Who:** freelancer, bookkeeper, creator, small-office admin uploading ID/proof documents monthly.
- **Pain moment:** every client/government portal has slightly different limits; same fight, every month.
- **Today:** bookmarks a handful of compressor sites; manual quality guessing.
- **Stakes:** billable time burned; client documents on third-party sites.
- **Note:** this segment is served first by the CLI (MVP); Segments A/B are served
  fully once the desktop app lands (Phase 2).

### Shared assumptions (all segments)
- Requirement text is available to copy/paste (English wording in v1).
- Use is deadline-driven and infrequent per portal — the tool must be obvious in under a minute.
- The user can run a small local app / CLI on their own computer; no account, no support desk.

### Explicit non-targets (for now)
- Mobile-only users with no computer (desktop/CLI-first MVP — honest limitation)
- Professional designers/photographers needing batch, color-managed pipelines
- Enterprises/IT departments bulk-processing identity documents (procurement/compliance cycles)
- Anyone wanting edits, beautification, or in-portal auto-submission

> Repo readers/recruiters are an *audience* of this project (the demo is part of
> the product), but they are not product users and design decisions don't target them.

## 3. The intended outcome

User provides two things: **(a)** a file they already have, **(b)** the portal's
requirement text. The tool returns **one compliant file + a proof table**:

```
photo_compliant.jpg  (98 KB)
  ✓ Format        JPEG          required: JPEG
  ✓ File size     98 KB         required: under 100 KB
  ✓ Dimensions    200x230 px    required: 200x230 px
  ✓ Aspect ratio  0.870         required: 200:230
```

If compliance cannot be achieved, the tool says so plainly and writes nothing
it cannot verify. **"Proven compliant" beats "probably compliant."**

Before any transform, the tool **shows the parsed constraints** (the `Spec`) in
plain words for a sanity check — never silently. Success means a **new output
file (original untouched)** plus the proof table; the same outcome/exit-code
story applies to the CLI (MVP) and the desktop app (Phase 2) — see
`app-flow.md` for the full journeys and failure branches (unreadable/oversized
file, unparsable or impossible requirements, output clash, verify-mismatch).
If pasted text cannot be parsed confidently, **Manual settings** (FR-18, spec 2.6) bypasses parsing with user-set values within supported caps - same `Spec`, same verification. Parked-for-spec items below were resolved in Stage 2: crop-vs-pad default, output naming,
desktop framework (D7).

## 4. Guiding principles (non-negotiable)

1. **Safety first — complete safety for user data.**
   User files (images, PDFs, documents) never leave the machine. No upload, no
   accounts, no telemetry, no cloud fallback. This is the product's core promise,
   because the files involved are identity documents.
2. **No AI model in v1.**
   Requirement wording is templated enough for a deterministic parser tested
   against real examples. No network, no API key, no model — therefore no model
   can ever read user data. If AI is ever added post-MVP, it may receive only
   pasted requirement text — **never** image/PDF bytes, filenames, or metadata —
   and its output stays untrusted until validated (details in `spec.md`).
3. **Verified, or it didn't happen.** Every output is re-inspected against every
   parsed constraint before being written. Unverifiable = failure, loudly reported.
4. **Never destroy the original.** Output is a new file; malformed/hostile inputs
   must fail without crashing, overwriting, or partial writes.
5. **One language in the codebase.** No polyglot glue. The specific language is a
   `spec.md` gate decision (see §7) — the *rule* (single language) is already locked.
6. **Core first, visuals second.** The CLI core (parse → transform → verify) is the
   product. Desktop polish comes after the core is proven, never before.

## 5. Success criteria (targets agreed Step 1.6 — measurable versions go in `spec.md` + evals)

- [ ] A non-developer can go from "4MB photo + portal text" to a compliant file in under 60 seconds, with no account and no network (CLI transform itself: under 10 seconds on the dev machine).
- [ ] On a corpus of 20+ real portal requirement texts: ≥90% parsed correctly and **0 silent mis-parses allowed** — unparsable text fails loudly, never guesses (evals measure this).
- [ ] **100%** of "success" outputs provably satisfy format, byte limit, dimensions, and aspect ratio — verified by re-inspection, in tests.
- [ ] Zero network calls in v1 (auditable: core has no networking dependency).
- [ ] **100%** of the malformed/truncated/oversized safety set is rejected safely — no crash, no partial file, original untouched.
- [ ] A 10-second demo (GIF/video) shows the whole loop: drop file → paste
      requirements → compliant file → all-green checkmark table.

## 6. Non-goals (explicitly out, to protect focus)

- No cloud processing, accounts, subscriptions, or ads.
- No AI vision / image understanding, no generative editing, filters, or beautifying.
- No portal auto-submit — we make the file compliant; the user uploads it.
- No generic image editor or PDF suite. PDF *output* may come post-MVP only as a
  minimal writer in the chosen language; PDF *input* parsing is out until the
  chosen ecosystem supports it natively.
- No job-application/resume tooling (excluded by the catalog by design).

### Scope categories (approved Step 1.5)

- **In (MVP):** FR-01…13 — local file + requirement text in → parsed spec →
  convert/resize/compress-to-target → verified proof table, via CLI, fully offline.
  Manual-settings mode (user-set format/size/dimensions within supported caps) is the
  fallback when pasted text can't be parsed confidently — same Spec, desktop Phase 2
  (CLI equivalent is --spec JSON, MVP).
- **Phase 2:** desktop app (FR-12) over the same core, after CLI v0.1 ships.
- **Conditional / stretch:** PDF output/input, HEIC, batch mode (FR-14…17) —
  only with evidence the chosen language's ecosystem supports them (D6/D7).
- **Out:** the five non-goals above.

**Boundary rule:** conditional items need gate evidence + explicit approval to
enter scope; any scope change updates this file (§6/§7) first, then the
affected plan/spec/build docs — never code first.

### Deferred formats roadmap (post-MVP — tracked, do not forget)

MVP is image-only (above). The following are **committed roadmap items, not dropped scope**,
promoted one at a time *after MVP (M4) ships*, each via: demand evidence → dependency/security
review → `intent.md` D6 update → `spec.md` amendment → evals → implementation.

1. **PDF output** (image → PDF, minimal writer) — first candidate; no parser risk.
2. **HEIC/HEIF input** — evaluate pure-Rust decoder maturity/security first.
3. **SVG input** (rasterize) — on demand evidence; renderer dependency review.
4. **PDF input** (compress existing PDF to target) — largest; parser library evaluation + own safety evals.
5. **AVIF decode/output, TIFF output** — only on demonstrated portal demand.

Until promoted, every one of these fails loud as unsupported (MVP behavior, spec §2.3/§2.4) — never silently.

## 7. Decision log

| # | Decision | Status |
|---|---|---|
| D1 | Build Catalog idea **#09 Upload Spec Shaper** only | ✅ Confirmed |
| D2 | Safety: local-only processing, **no network in v1** | ✅ Confirmed |
| D3 | **No AI model in v1**; deterministic parser; future AI (if any) never receives user files | ✅ Confirmed |
| D4 | **Single-language codebase** — no polyglot glue, no external binaries called from the app | ✅ Confirmed (rule) |
| D5 | CLI core first, desktop second | ✅ Confirmed (direction) |
| D6 | HEIC / PDF support only if the chosen language's own libraries support it; never promised for MVP | ✅ Confirmed (boundary) |
| D7 | **Which single language?** Probe complete 2027-01-01 (spec §2.1): Rust image pipeline PASS on this machine; Blood 0.0.28 installs + checks OK but native link blocked (no Windows SDK); GPUI compile also blocked on WinSDK | ✅ **LOCKED: Rust** (rustc/cargo 1.100.1; image 0.25.10 probe-resolved) |
| D9 | **Manual settings fallback** — user sets output format/size/dimensions directly (within supported caps, §2.4), bypassing text parsing; reachable from parser-error state, prefilled with any successfully parsed fields | ✅ Approved 2027-01-01 (spec §2.6) |
| D8 | Desktop visuals priority: GPUI > iced > egui (Rust chosen, D7) | ✅ GPUI retained Phase-2 target — **conditional on installing Windows SDK before M5** (probe: GPUI build.rs panicked “Failed to find the Windows SDK”) |

> Note: `README.md` currently documents the pure-Blood variant from an earlier
> stage. It will be rewritten to match the D7 outcome once `spec.md` locks the stack.

### Open questions parked for Stage 2 (not decided in Stage 1)

- ~~Crop-to-fit vs pad/letterbox~~ ✅ resolved spec §2.4: center crop-to-fill, no pad in v1
- ~~Output filename/location convention~~ ✅ resolved spec §2.6: `<stem>_compliant.<ext>` + suffix, never overwrite
- ~~"100KB" = 1000 or 1024 bytes~~ ✅ resolved spec §2.2: KB = 1024 (KiB/MiB explicit); per-fixture exceptions in evals
- ~~Desktop framework/dark-mode/components~~ ✅ resolved spec §2.6: GPUI (conditional WinSDK), follow-system dark mode, gpui-component inputs
- ~~Exact decode caps~~ ✅ resolved spec §2.4: 64 MiB / 60 MP / 30,000px (detailed perf budgets spec §2.7)

## 8. Risks at intent level (approved Step 1.9 — detail in `spec.md`)

- **Toolchain risk (now evidenced):** Rust core works on this machine (probe §2.1 PASS); GPUI and Blood-native both blocked by the missing Windows SDK. Mitigation: CLI-first (M4 ships without SDK); install Windows SDK before M5 desktop; GPUI fallback to egui/iced only if it still fails after SDK.
- **Parser long tail:** exotic portal phrasing may not parse. Mitigation: fail
  loudly, grow fixtures from real failures; revisit AI only with evidence.
- **Scope creep:** HEIC, PDF, desktop, batch, presets each look "small."
  Mitigation: §6 non-goals + the stage order below; core ships before any of them.
- **Format gaps:** whatever the chosen stack cannot decode/encode stays out of MVP.

## Assumptions & constraints (approved Step 1.7 — detail in `technical-requirements.md` P2)

### Assumptions (if wrong, the project adjusts — not silently)

- Portal requirement wording is templated enough for a deterministic parser
  (wrong → parser coverage misses 1.6 targets; grow fixtures, revisit only with evidence).
- Requirement text is English and copy/paste-able (wrong → non-English portals out of v1 scope).
- Input file already exists locally and is readable; typical source is a multi-MB phone photo
  (wrong → onboarding/import help needed, not in MVP scope).
- Encoder byte-size responds monotonically enough to quality for bounded search
  (wrong → search strategy revisited in `spec.md` tests; verification still guards output).
- Solo, weekend-scale build on a Windows dev machine, with no budget for paid APIs/services
  (wrong → estimates/plan in P5 revisited before Stage 2).

### Constraints (hard — from §§4/6/7, detailed as TR-1…TR-5 in P2)

- **Safety:** no network in v1, no AI model, decode caps enforced (numbers in `spec.md`),
  no crash path on untrusted input, no partial/overwriting output.
- **Single language:** codebase in one language only, deps version-pinned, no external
  binaries called by the app. *Which* language is D7 — gated in Stage 2, not here.
- **Formats:** only what the chosen ecosystem natively supports (D6) — final list in `spec.md`.
- **Platform/build:** Windows-first; artifacts in `PROJECT/build/` (git-ignored); repo root is `PROJECT/`.
- **Correctness:** deterministic transform, independent verification, bounded search termination.

## 9. Stage roadmap — file by file, step by step

| Stage | File | Purpose | Key content (to be planned step by step) | Status |
|---|---|---|---|---|
| 1 · Plan | **`intent.md`** (this file) | Why, for whom, principles, success, non-goals | Problem, users, outcome, safety/no-AI principles, success criteria, decision log, stage map | ✅ Complete (2026-12-31) |
| 2 · Design | `spec.md` | What exactly gets built | **D7 language gate** (+ probe result) · functional spec: `Spec` schema, parser grammar, pipeline algorithm (resize/crop/binary-search recompress), verification rules, CLI contract, desktop screens/states (if any) · non-functional: safety limits, error behavior, formats in/out · edge cases · acceptance criteria mapped to evals | ✅ Complete (2027-01-01) |
| 3 · Build | `agent.md` | How an agent/developer builds it | Repo layout · language/style rules · build/test/run commands · phase order (core → verify → demo → desktop) · safety do/don't list · definition of done per phase · commit/PR habits | ⏳ Later |
| 4 · Test | `evals/` + hooks | Proof it works (and stays working) | Requirement-fixture corpus (20+) · parser evals · pipeline/byte-target tests · property tests ("success ⇒ always compliant") · malformed-input safety tests · pre-commit hooks (format/lint/test) wired to the chosen toolchain | ⏳ Later |
| 5 · Deploy & support | `deploy.md` / `support.md` (later) | Ship & sustain | Packaging/install · release process · README demo GIF · versioning/changelog · issue handling & support policy | ⏳ Deferred |

## 10. Plan-stage next steps (still inside Stage 1)

Completed 2026-12-31 - retained below as the Stage-1 record. Current stage pointers live in section 9 (Stage 2 complete; Stage 2.5 in review; Stage 3 next).
Each subsection is drafted → reviewed/corrected by you → only then marked done.
Nothing in Stage 2+ starts until the §11 gate is fully approved.

---

## 11. Stage 1 completion checklist (gate — all must pass before Stage 2)

| Step | Plan-stage item | intent.md § | Status |
|---|---|---|---|
| 1.1 | Problem statement & evidence | §1 | ✅ Approved (2026-12-31) |
| 1.2 | Target users & pain moment | §2 | ✅ Approved (2026-12-31) |
| 1.3 | Intended outcome (intent-level journey) | §3 | ✅ Approved (2026-12-31) |
| 1.4 | Guiding principles (safety, no-AI, verified, single-language, core-first) | §4 | ✅ Approved (2026-12-31) |
| 1.5 | Scope & non-goals | §6 | ✅ Approved (2026-12-31) |
| 1.6 | Success criteria (with target numbers to agree) | §5 | ✅ Approved (2026-12-31) |
| 1.7 | Assumptions & constraints | after §8 + P2 | ✅ Approved (2026-12-31) |
| 1.8 | Decision log & open questions (incl. D7 language) | §7 | ✅ Approved (2026-12-31) |
| 1.9 | Intent-level risks & mitigations | §8 | ✅ Approved (2026-12-31) |
| 1.10 | **Gate review:** you read the full file, request changes, approve | §11 | ✅ Approved (2026-12-31) — Stage 1 COMPLETE |


### Plan-stage documents (Stage 1 deliverables — review in this order)

| # | Document (in `PROJECT/plan/`) | Covers | Review step |
|---|---|---|---|
| P1 | `project-requirements.md` | FR-01…17, goals, success measures | 1.1–1.6 |
| P2 | `technical-requirements.md` | Safety/quality constraints, D7 gate criteria | 1.7 |
| P3 | `app-flow.md` | CLI + desktop journeys, failure branches | 1.3 |
| P4 | `ui-ux-design.md` | UX principles, screens, visual direction | 1.3 |
| P5 | `implementation-plan.md` | Milestones M0–M6 mapped to stages, estimates, risks | 1.5/1.6 |
| P6 | `deployment-build-plan.md` | Build location/pinning, artifacts, release & support outline | 1.6 |
**Gate clarification (important):** the Stage 1 gate approves `intent.md` (§§1–9)
and accepts P1–P6 only as **drafts at their current stage maturity**. It does
NOT complete them — each finishes in its lifecycle stage (see header of each
document: requirements/technical/flow/UX → Stage 2 · implementation → Stage 3 ·
deployment → Stage 5). Requiring them "complete" now would force fake detail
before design/build/deploy exist.

**Stage 1 is complete only when:** 1.1–1.9 are approved, 1.10 gate review is
signed off by you, and this header is changed from "IN PROGRESS" to "COMPLETE".
Until then: no `spec.md`, no `agent.md`, no evals, no code.

---

*Status: LOCKED — Stage 1 (Plan) complete 2026-12-31.
Stage 2 (Design) may now start; design and code follow this intent.*

























# Learnings — Upload Spec Shaper (read-later lesson journal)

> **How to use:** I keep developing fast in chat; you read this later to actually learn.
> Updated **every conversation/build step** (rule: AGENTS.md §5.6). Skim the headings
> first, then read the lesson for the milestone you're curious about.
> Last updated: 2027-01-02 · Current milestone: M1 built (PR #2 open) · Next: M2 pipeline

**Working agreement (2027-01-02):** We build fast in chat. Every build/conversation also maintains
(1) this journal — the matching lesson appended on the same branch/PR; and (2) Git properly —
branch per milestone, small conventional commits with hooks green, push, PR to `main`.
The owner reads lessons later at their own pace; chat itself stays quick and focused on building.

## Index

| Lesson | Topic | Status |
|---|---|---|
| 0 | Whole project from zero: problem, flow, words, tech-and-why, planning stages | ✅ 2027-01-02 |
| M2 | How resizing, cropping and compression-to-exact-size actually work | ⏳ after M1 merge |
| M3 | Verification, proof tables, exit codes, writing files safely | ⏳ |
| M4 | Shipping: release builds, demo GIF, checksums | ⏳ |
| M5 | Desktop window (GPUI): events, state, manual mode UI | ⏳ |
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

---
*Append new lessons below as milestones complete. Keep each lesson skimmable:
concept → why → files → commands → one check question (AGENTS.md §5.6).*

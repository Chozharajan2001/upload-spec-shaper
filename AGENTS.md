# AGENTS.md — Working Instructions (Upload Spec Shaper)

> How any coding agent/developer must work in this repo. Behavioral guidelines
> (§§1–4, adopted verbatim in intent) merged with project-specific rules (§5).
> This file is **not** Stage 3's `agent.md` (build instructions, written later);
> this file governs behavior from Stage 1 onward.

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.** Before implementing:

- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them — don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

## 2. Simplicity First

**Minimum code that solves the problem. Nothing speculative.**

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" or "configurability" that wasn't requested.
- No error handling for impossible scenarios.
- If you write 200 lines and it could be 50, rewrite it.

Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.

## 3. Surgical Changes

**Touch only what you must. Clean up only your own mess.**

When editing existing code/docs:

- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- If you notice unrelated dead code, mention it — don't delete it.

When your changes create orphans:

- Remove imports/variables/functions that YOUR changes made unused.
- Don't remove pre-existing dead code unless asked.

The test: every changed line should trace directly to the user's request.

## 4. Goal-Driven Execution

**Define success criteria. Loop until verified.**

Transform tasks into verifiable goals:

- "Add validation" → "Write tests for invalid inputs, then make them pass"
- "Fix the bug" → "Write a test that reproduces it, then make it pass"
- "Refactor X" → "Ensure tests pass before and after"

For multi-step tasks, state a brief plan:

```
1. [Step] → verify: [check]
2. [Step] → verify: [check]
3. [Step] → verify: [check]
```

Strong success criteria let you loop independently. Weak criteria ("make it work") require constant clarification.

## 5. Project-specific instructions (merged)

### 5.1 Stages & document lifecycle — never jump ahead, never force completion
- Stages in order: **1 Plan** (`plan/intent.md` + plan docs) → **2 Design** (`spec.md`) →
  **3 Build** (`agent.md`) → **4 Test** (evals/hooks) → **5 Deploy & Support** (later).
- A stage starts only when the previous gate is approved by the user (§11 of `intent.md`).
- Documents in `plan/` are **living**: each starts in Stage 1 and *completes in its own
  lifecycle stage* (see its header). Never force a doc "complete" early, and never
  invent detail for a later stage to look finished now.
- Before calling any document done/todo, check its Lifecycle header.

### 5.2 Safety is the product (intent.md §4 — applies to every change)
- User files never leave the machine. **No network in v1. No AI model in v1.**
- If AI is ever proposed (post-MVP only): it may receive only pasted requirement
  text — never image/PDF bytes, filenames, or metadata — and its output is
  untrusted until validated/shown to the user.
- Verified-or-failed: no unverified output file. Never overwrite/modify the original.
- Malformed input must fail cleanly — no crash path on untrusted data.

### 5.3 Scope discipline (simplicity, project flavor)
- **One language in the codebase** — no polyglot glue, no external binaries called by the app; the *specific* language is the D7 gate decision (Stage 2), the rule itself is locked now (intent.md §4.5).
- Build only the current approved milestone (implementation-plan M0–M6); core CLI
  before desktop; deferred formats (PDF output → HEIC eval → SVG → PDF input) are post-MVP roadmap only (intent §6) — never sneak into MVP, never drop from tracking.
- **Manual settings (FR-18):** desktop manual mode builds the identical `Spec` within supported caps (spec 2.4/2.6); reachable from parser errors, prefilled with parsed fields. Never a second pipeline.
- Conditional items stay conditional until their gate (D7 language, format support)
  is decided by probe + user approval — present tradeoffs, never pick silently.

### 5.4 Workspace & git
- Everything deliverable lives in `PROJECT/` (this repo): code, docs, `build/` outputs.
- Workspace-root files (research extracts, scratch tools) are ours, never ship, never commit here.
- Git repo root is `PROJECT/`; remote is GitHub `origin` (public portfolio repo).
  **Solo-hybrid branching:** milestone/major/risky work goes on `type/short-description`
  branches (`feat/`, `fix/`, `docs/`, `test/`, `chore/`) with a PR to `main` (summary +
  verification evidence), squash-merged and branch-deleted after checks. Small fixes/docs
  may commit directly to `main` (conventional message, hooks green, atomic). `main` is
  protected against force-push and deletion only — direct small commits stay allowed.
- Commit only at approved gates/milestones with messages tracing to the stage/step being
  completed; never commit on speculation, and never with red hooks/tests.
- Build artifacts go to `PROJECT/build/` and stay git-ignored.

### 5.5 Verification habit for this project
- Every step ends with a check the user can see: file exists/headings, `git status`,
  test/eval output, or a demo — never "should work."
- Multi-step work: state `step → verify: check` up front (§4) and report each check.



### 5.6 Teaching mode (owner is learning by vibe-coding)
The user may know nothing about this project. Every build step must teach, briefly:
- **Before code:** the concept in plain words + why we are doing this step now.
- **During/code tour:** what each file/module does, in user-visible behavior terms first, code names second.
- **Jargon:** define every new term (crate, fixture, hook, branch, …) at first use — never assume.
- **After:** the exact command the user can run to see it work + what output proves success.
- **Check understanding:** end with one small question or tiny exercise; welcome interruptions ("explain simpler") at any time.
- Keep lessons short and tied to the current milestone — no textbook dumps.
- **Learnings journal:** after every goal/implementation conversation, append that lesson to `../learnings.md` (workspace root \u2014 the owner's personal journal, *outside* this git repo; never commit or push it) \u2014 concept, why, files, commands, one check question. Every goal/milestone gets its lesson. The owner reads it later; keep it skimmable.
- Keep lessons short and tied to the current milestone — no textbook dumps.

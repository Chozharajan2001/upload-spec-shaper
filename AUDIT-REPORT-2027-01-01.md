# Audit Report — Upload Spec Shaper (2027-01-01)

> Scope: every file in `PROJECT/` (git repo) + workspace-root context.
> Method: file inventory, heading/status extraction, FR/TR traceability,
> link resolution, stale-wording grep, encoding (NUL) scan, HTML structural
> checks, cross-doc number/decision consistency spot-checks.
> Reference requirements: `plan/intent.md` (Stage 1, locked) + `spec.md` (Stage 2, complete).

## Executive verdict: ✅ ALIGNED — with 0 critical contradictions

All locked decisions (D1–D9) are consistently reflected in the spec; traceability
FR-01…18 and TR-1…5 is complete at parent level; links resolve; encoding is clean.
**9 medium/minor consistency fixes** remain (listed below) — mostly *stale open-question
sections and missing manual-mode mentions in secondary docs*. None changes a locked
decision. One process risk: latest amendments are **uncommitted**.

## Inventory (PROJECT/, excl. .git)

| File | Size | Lines | Role/state |
|---|---:|---:|---|
| `.gitignore` | 305 B | 14 | build/target/OS ignores, `.gitkeep` exception |
| `AGENTS.md` | 5,041 B | 75 | working instructions (modified, uncommitted) |
| `README.md` | 3,774 B | 45 | public doc, rewritten this sweep (modified) |
| `screen-outline-spec.html` | 36,486 B | 433 | Stage 2.5 wireframes, untracked |
| `spec.md` | 26,190 B | 359 | Stage 2 COMPLETE (modified since commit) |
| `plan/intent.md` | 21,827 B | 264 | Stage 1 LOCKED (modified since commit) |
| `plan/project-requirements.md` (P1) | 4,258 B | 51 | Completed Stage 2 |
| `plan/technical-requirements.md` (P2) | 3,788 B | 39 | Completed Stage 2 |
| `plan/app-flow.md` (P3) | 3,217 B | 37 | Completed Stage 2 |
| `plan/ui-ux-design.md` (P4) | 3,527 B | 39 | Completed Stage 2 |
| `plan/implementation-plan.md` (P5) | 3,572 B | 29 | Direction approved; completes Stage 3 |
| `plan/deployment-build-plan.md` (P6) | 2,770 B | 32 | Outline; completes Stage 5 |
| `build/.gitkeep` | 5 B | 0 | keeps ignored build dir |

Git: HEAD `8662143` (Stage 2) ← `ac29125` (Stage 1). Working tree: 9 modified + 1 untracked (HTML).

## Verified passes

1. **Decision alignment D1–D9 ↔ spec:** D1 #09 only · D2 local/no-network (§2.6) ·
   D3 no-AI + boundary (§2.3/§4.2) · D4 single-language (§2.1) · D5 CLI-first (§2.6) ·
   D6 conditional formats (§2.4/roadmap) · D7 Rust locked (§2.1) ·
   D8 GPUI conditional-WinSDK (§2.6) · D9 manual fallback (§2.6/FR-18). No contradictions.
2. **FR traceability:** P1 lists FR-01…18; spec §2.8 maps every FR (grouped rows cover
   01/02, 04/05, 07/08, 14–17 conditional) to a spec section + named planned eval.
3. **TR traceability (parent level):** TR-1…5 all mapped in §2.8 (see finding F-08 for sub-IDs).
4. **Numbers consistency:** KB=1024 (9 hits), 64 MiB (4), 60 MP, 30,000px, DPI 65,535,
   ≤32 encodes, perf ≤10s worst-case — same values in intent/spec/P1/HTML04B.
5. **Lifecycle headers:** P1–P4 `Completed Stage 2`; P5 →Stage 3; P6 →Stage 5;
   intent LOCKED Stage 1; spec COMPLETE. Matches gate history.
6. **Links:** 15/15 relative markdown links resolve. HTML: 8 cards (01,02,03,04,04B,05,06,07),
   index includes 04B, 0 scripts, 0 external URLs, `@media print` + `break-inside:avoid` present.
7. **Encoding:** NUL scan clean across all .md/.html (post P6 repair).
8. **Stage boundary:** no `agent.md`, `evals/`, `src/`, or `Cargo.toml` in repo — Stage 3 correctly not started.
9. **Gitignore:** `build/*` ignored except `.gitkeep` (verified earlier via check-ignore).
10. **Deferred-formats roadmap** present in intent §6, P1, P2, P3, P4, P5 (M6a–d), P6, spec §2.4, AGENTS §5.3, HTML — order consistent everywhere (PDF-out → HEIC → SVG → PDF-in).

## Findings (fix list — none block Stage 3 design decisions, all should be swept before commit)

| ID | Sev | Location | Finding | Recommendation |
|---|---|---|---|---|
| F-01 | Medium | P1 `## Open questions for spec stage` | Lists KB definition, crop-vs-pad, output naming, D7 format list as open — **all resolved** (spec §§2.2/2.4/2.6/2.1). Section contradicts P1's own Completed-Stage-2 header. | Replace with resolved-pointer list (each → spec §). |
| F-02 | Medium | P2 `## Open questions` | Caps + output-naming listed open — resolved §2.4/§2.6. Only GPUI final pin genuinely remains (M5). | Same resolved-pointer treatment. |
| F-03 | Medium | P4 Screen inventory table | No **Manual Settings** row (added later: spec §2.6, HTML 04B, FR-18). Inventory thus incomplete vs wireframe. | Add Manual row (variant of Spec Preview; caps; prefill path). |
| F-04 | Medium | P3 desktop main flow (numbered steps) | Manual branch absent from the happy-path steps (only mentioned in failure row). | Add alternate step: "or Set manually (04B) → same Spec → Shape". |
| F-05 | Medium | intent §3 outcome + §10 | §3 predates manual mode (no fallback mention). §10 still present-tense Stage-1 instructions ("complete section by section… Nothing in Stage 2+ starts") although Stage 1 is complete/locked. | §3: one manual-fallback sentence. §10: add "completed 2026-12-31" banner, keep as history. |
| F-06 | Medium | `AGENTS.md` | 0 mentions of "manual" — M5 builders relying on AGENTS.md §5 could miss FR-18. | One bullet in §5.3 (manual = same Spec, caps, FR-18). |
| F-07 | Minor | spec §2.6 desktop table vs manual subsection | Manual subsection says the desktop table "gains a Manual settings state", but the table itself has no Manual row (state is defined in the subsection below the table). | Add Manual row to the §2.6 desktop table (or reword sentence). |
| F-08 | Minor | spec §2.8 TR mapping | Only TR-1…5 parents mapped; sub-IDs TR-1.1…1.6, TR-3.1…3.4 covered implicitly. | Add explicit "parent row covers sub-IDs" note (cheaper than 10 rows). |
| F-09 | Minor | P5 Estimates | Still "intent level, to firm up in spec/agent" with M0 "hours" — probe actuals now known (image build 6m03s default-features; GPUI 644 pkgs, SDK-blocked; WinSDK install time unbudgeted). | Add actuals note + WinSDK-install allowance line for M5. |
| F-10 | Minor | P1 table order + spec §2.8 order | FR-18 row sits before FR-17 (insertion artifact). Cosmetic. | Reorder FR-18 after FR-17 in both tables. |
| F-11 | Minor | P4 `## Open questions for spec stage` heading | Post-completion, heading is historical; GPUI-component bullet ("decided in spec.md") vs §2.6 "exact API pinned at build" — direction resolved, detail Stage 3. Acceptable, could retitle "Resolved in Stage 2". | Retitle/reword at sweep. |
| F-12 | Info | Working tree | 9 modified + HTML untracked since `8662143` — HEAD does not yet contain manual-mode/deferred/sweep amendments. Intentional (awaiting your approval) but is the main loss/confusion risk. | Commit bundle after F-01…F-11 fixes + your wireframe approval. |
| F-13 | Info | Workspace root `tools/probes/` | ~1.47 GB of probe build artifacts (Rust/GPUI `target/`, Blood hello) outside repo. Not a git issue; disk housekeeping. | After approval, delete `target/` dirs; keep probe sources/logs/runbook. |
| F-14 | Info | `.gitignore` | `.blood-cache/` retained after Blood rejection — harmless legacy. | Optional removal at sweep. |

## Requirement alignment summary

| Requirement source | Aligned? | Evidence |
|---|---|---|
| Intent principles (§4: safety/no-AI/verified/single-lang/core-first) | ✅ | spec §§2.1–2.6 implement each; AGENTS §5 mirrors |
| Intent success targets (§5: ≥90%+0 silent, <60s/<10s, 100% verify, 0 network, safety, ≤10s demo) | ✅ (as targets) | §2.7 budgets + §2.8 eval map; demo is Stage 5 |
| Intent scope categories (§6: MVP/Phase2/Conditional/Out) | ✅ | spec format locks + deferred roadmap (all docs) |
| P1 FR-01…18 | ✅ mapped | §2.8 acceptance table (F-10 ordering only) |
| P2 TR-1…5 | ✅ parent-mapped | §2.8 (F-08 sub-ID note) |
| Manual fallback (FR-18/D9) | ⚠️ mostly | spec/HTML/P1/P5 ✅; missing in P3 steps, P4 inventory, AGENTS (F-03/04/06) |
| Deferred formats (PDF/HEIC/SVG) | ✅ tracked | all docs (F-01/F-02 are stale *question lists*, not missing roadmap) |
| Stage gates/lifecycle | ✅ | headers + intent §9 + commits ac29125/8662143 (F-12 pending commit) |

## Recommended sweep order (single commit after your approval)

1. F-01, F-02 (resolved-pointer rewrites) → 2. F-03, F-04, F-05, F-06, F-07 (manual coverage) →
3. F-08, F-09, F-10, F-11, F-14 (polish) → 4. verify (grep/links/NUL) → 5. commit
   `docs: manual fallback, deferred formats roadmap, audit sweep` → 6. optionally clean probes (F-13).

*End of audit. No locked decision needs revisiting; fixes are documentation consistency only.*

# /workorder: model tiers, and why

Read this when choosing or changing a tier, or when a cost question comes up. `SKILL.md` § "Model tiers" keeps the spawn table every launch needs.

Incidents, dates and figures cited here (ForgePact, `forgepact-*` workorder slugs, the UI redesign, the bug batch) are from the sister project hero-siege-offline-toolkit, where this pipeline was calibrated; the procedure itself is engine-independent.

Set in each agent's frontmatter, with an `effort:` beside every tier that
takes one: `planner` opus/high, `implementer` opus/high, `consultant`
opus/xhigh, `instrument-blindness-reviewer` opus/high, the other reviewers
sonnet/medium, `live-operator` opus/medium, `verifier` haiku/medium, `scribe`
haiku/low. A variant runs its source's model at the effort in its name
(`planner-max` is opus/max). No agent runs fable since 2026-12-23
(§ "Opus 5.6 replaces Fable" below).
Override the model for one run by passing `model` on the Agent call.
Effort has no per-call override on the Agent tool, which is why it is pinned
— an agent without one inherits whatever the session runs at.

**Effort variants choose effort per spawn.** An agent's
`effort-variants:` line lists the other levels /workorder runs it at, and
`py -3 tools/sync_agent_tooling.py` writes one `<agent>-<level>.md` for each,
same body, own `name:` and `effort:`; `tests/test_agent_tooling_sync.py`
fails a variant that drifted from its source. Today: `planner-medium`,
`planner-xhigh`, `planner-max`, `implementer-medium`, `implementer-xhigh`
and `consultant-max`.
Spawn the variant by name, in a driver's `Agent` call and in
`workorder-rounds.js` alike. A Workflow `agent()` call does accept an
`effort` option, but whether it beats the agent's own pinned `effort:` is
not documented, and a transcript records no effort level at all, so the
name is the one spelling that both runs at that effort and lets
`workorder_audit.py` see it (`split_effort_variant`; `--calibrate` reports
per role, model *and* effort). To add a level, add it to the source's
`effort-variants:`, re-run the sync, and name it in a table here.



**The driver is the session itself**, so no frontmatter pins it: run the
session that runs /workorder on `opus` at `medium` effort, and raise it to
`high` for a session whose product is the driver's own judgement (triaging a
bug batch into items, deciding how to split a plan). Drivers were 30% of the
calibration set's spend over hundreds of turns, many above 300K tokens, and
effort is paid on every one of them. Their job is routing by written rules;
the hard calls already go to `consultant` and replans to the planner, and the
driver failures the audit recorded (R10) were discipline, not reasoning,
which more effort does not fix. Chosen 2026-10-06 (#436), not measured.

## Opus 5.6 replaces Fable (owner, 2026-12-23)

Claude Opus 5.6 and Sonnet 5.6 came out on 2026-12-21 at the 5.5 models'
prices. The `opus` alias already resolves to `claude-opus-5-6` in this
machine's transcripts, so every opus agent moved to it with no file changed.
What needed a decision was Fable. Artificial Analysis Intelligence Index
v5.1, read 2026-12-23 from the data behind its model pages, as Intelligence
Index / its Engineering score / cost per task:

| Effort | Opus 5.6 | Fable 5.2 | Sonnet 5.6 | Haiku 5.5 |
|---|---|---|---|---|
| max | 64.8 / 69.3 / $11.56 | 61.6 / 68.4 / $32.63 | 59.1 / 63.4 / $7.89 | 34.1 / 38.8 / $2.28 |
| xhigh | 62.0 / 66.9 / $3.48 | 59.0 / 66.1 / $18.26 | 57.4 / 61.5 / $2.83 | 31.2 / 36.1 / $1.33 |
| high | 61.2 / 65.9 / $2.20 | 58.1 / 65.0 / $11.00 | 54.2 / 58.7 / $1.42 | 26.3 / 32.2 / $0.84 |
| medium | 58.9 / 64.1 / $1.62 | 53.5 / 61.3 / $4.61 | 49.1 / 53.7 / $0.74 | 22.1 / 29.0 / $0.46 |
| low | 58.7 / 63.7 / $1.44 | 50.6 / 57.8 / $3.74 | 45.9 / 50.6 / $0.56 | 17.2 / 24.9 / $0.18 |

(v5.1 is a new index: do not compare these with the v5.0.1 tables below. On
it Opus 5.5 scores 45 at medium and 55 at max, per Anthropic's release post.)

Opus 5.6 is above Fable 5.2 on both scores at every effort, for 32-39% of
the cost at low, medium and max and about a fifth at high and xhigh. So Fable
has no point left to be routed to, and the quota problem the section below
solves by rationing goes away with it:

| Spawn | Was | Now | Index, was → now | Cost per task, was → now |
|---|---|---|---|---|
| `planner` | fable / medium | opus / high | 53.5 → 61.2 | $4.61 → $2.20 |
| `planner-xhigh` | fable / high | opus / xhigh | 58.1 → 62.0 | $11.00 → $3.48 |
| `planner-max`, `consultant-max` | fable / high | opus / max | 58.1 → 64.8 | $11.00 → $11.56 |
| `implementer-xhigh` | fable / medium | opus / xhigh | 53.5 → 62.0 | $4.61 → $3.48 |

- **`max` is used again, only for the second replan and the hard
  consultation.** It costs 3.3x `xhigh` for +2.8, so it is for the two spawns
  where cheaper reasoning has already failed or one answer steers a hard
  row; they were 4 of 1,307 spawns below. It also separates `planner-max`
  from `planner-xhigh`, which had been one tier. Watch it for the
  exploration tail § "Haiku max reviewers, measured" describes.
- **The five `-opus` fallback twins are gone**, and so is the re-run in
  `workorder-rounds.js` that spawned them: they covered an unavailable fable.
  The `fallback:` and `|` grammar stays in `tools/sync_agent_tooling.py`,
  unused.
- **Opus low was not adopted for the medium roles.** It scores the same (58.7
  against 58.9) for 11% less, too little to give up `medium`'s margin on
  amendments, patch rounds and reviews without a measurement.
- **Sonnet 5.6 runs the two checklist reviewers** (§ "Sonnet 5.6 on the
  checklist reviewers" below) and nothing else. Its cache reads are $0.10, half
  of Opus's, and so were Sonnet 5.5's: the sections below that call the two
  prices equal, and the ratios built on that (`live-operator` at 1.26x), used
  a wrong $0.20. Sonnet 5.6 medium (49.1, $0.74) also scores above what Opus
  5.5 medium did (45). Above `medium` it has no place: Sonnet high costs what
  Opus low does and scores 4.5 points less.
- **`verifier` stays haiku / medium.** On the index Haiku now sits close to
  Sonnet low's cost for far less score, but the index's long tasks are not the
  verifier's short prompts, where it was measured at about $0.006-0.02 a run.

Static reading of a benchmark, not measured here: whether these tiers need
more or fewer rounds. `workorder_audit.py --calibrate` per role, model and
effort will say.

## Sonnet 5.6 on the checklist reviewers (2026-12-23)

`docs-sync-reviewer` and `decompile-output-guard` moved from opus/medium to
sonnet/medium after a replay. The docs cases are all seven past
`docs-sync-reviewer` runs in this project that blocked, cut at the commit they
reviewed and given their original prompt. Opus 5.6 re-ran the four that Sonnet
did not match, because a case picked for having been caught once flatters
whoever caught it.

| Case | Original (Opus) | Sonnet 5.6 medium | Opus 5.6 medium, re-run |
|---|---|---|---|
| c0 stale guide passage | blocked | found, required, non-blocking | the same |
| c1 release note | blocked | blocked | not re-run |
| c2 broken test, stale fixture | blocked | blocked on both | not re-run |
| c3 release-note overclaim | blocked | found, non-blocking | **missed** |
| c4 release-note overclaim | blocked | missed | missed |
| c5 spec ahead of its model | blocked | blocked | not re-run |
| c6 broken test, missing cases | blocked | cases found, non-blocking; **test missed** | blocked on both |

On the four cases both ran, each model missed two problems outright; Sonnet
cost $1.73 and Opus $4.01. The one place Opus was clearly better is c6, where
it ran the affected test. `verifier` and the final full suite also catch a
broken test, so this reviewer is not the only guard there.

`decompile-output-guard` has never blocked in this project (100 runs), so its
two cases were made up: a change with an invented listing in a doc and another
in a code comment, and the same change with facts only. Sonnet and Opus both
blocked on both listings ($0.08 against $0.16). On the clean one Sonnet passed
the legal check but blocked on a real indexing bug, which is outside this
agent's question. **Haiku 5.5 medium got both cases right for $0.004 each**;
it was not adopted, because two cases are thin evidence for the rule with the
highest stakes, and the difference is cents.

Not moved, and why: `live-operator` cannot be replayed without the game, and a
failed session costs the owner's time; `instrument-blindness-reviewer`,
planners and implementers do work whose product is judgement, and were not
trialled on Sonnet. Watch `workorder_audit.py --calibrate` and the findings
that reach `ai-review`; to undo, set `model: opus` in the two agent files and
run the sync.

## A quarter of the Fable spawns (owner, 2026-11-23; superseded 2026-12-23)

**The owner's reason.** Fable is not really cheaper than Opus in practice,
even on long tasks, and the Fable allowance runs out fast: it hit its limit
in the middle of the `niagara-vm-read` workorder. So about a quarter of the
jobs that ran on Fable keep it, chosen from the pipeline's measured spawn
mix, and the rest move to Opus at the tier each one's `-opus` twin already
had. No Fable role was mechanical enough for Haiku (the verifier and scribe
already are; the reviewers' Haiku trial is measured below).

**Measured** on every subagent transcript of this repository since Fable
came back (2026-11-09 to 2026-11-23): 1,307 spawns of the roles that ran
Fable until today, their `-opus` fallbacks counted with them. Tokens are
each transcript's input, cache reads and output summed. "Hard rows" are the
implementer and reviewer spawns of the 21 driver sessions that also spawned
`planner-xhigh` or `planner-max` (the concurrency and unknown-mechanism rows,
plus second replans): a proxy, since a transcript does not record its
triage row.

| Role | Spawns | Share of Fable spawns | Tokens | Share of Fable tokens | Mean tokens / spawn | Now |
|---|---|---|---|---|---|---|
| `implementer`, other rows | 776 | 59.4% | 4,384M | 64.0% | 5.7M | opus / high |
| `instrument-blindness-reviewer` | 312 | 23.9% | 214M | 3.1% | 0.7M | opus / high |
| `implementer`, hard rows | 125 | 9.6% | 825M | 12.0% | 6.6M | **`implementer-xhigh`, fable / medium** |
| `planner` | 68 | 5.2% | 735M | 10.7% | 10.8M | **fable / medium** |
| `planner-xhigh` | 22 | 1.7% | 614M | 9.0% | 27.9M | **fable / high** |
| `planner-max` | 4 | 0.3% | 83M | 1.2% | 20.7M | **fable / high** |
| `consultant` | 0 | 0% | — | — | — | opus / xhigh |
| `consultant-max` | 0 | 0% | — | — | — | **fable / high** |

What stays on Fable is **16.8% of the spawns and 32.9% of the tokens**
(219 of 1,307; 2,257M of 6,854M), about a quarter between the two counts.
The quota bills tokens, and the planners are few spawns but long ones, so
by spawn count alone the split looks smaller than it is. Kept: every plan
but an amendment's (the product every later phase is held to), the
implementer of the two hard triage rows (where a wrong mechanism costs
whole sessions), and the one hard consultation. Moved: the default
implementer, 69% of all Fable spawns, the high-volume reviewer and the
default consultant, each to the opus tier its twin ran (`implementer`
opus/high, `instrument-blindness-reviewer` opus/high, `consultant`
opus/xhigh); their twins are gone, and `implementer-xhigh` has its own
(`implementer-xhigh-opus`, opus/high). The name follows `planner-xhigh`,
the same rows' planner; it runs fable at medium, not xhigh effort.
In workflow mode the hard rows pass `--implementer-effort xhigh`.

Not measured: whether the opus implementer needs more rounds than the fable
one did on ordinary rows. `--calibrate` per role and model says, and a
rising round count there is the reason to move the line again.

## Tiers from score against cost (owner, 2026-11-10; the fable rows superseded 2026-12-23)

Every tier is read off the Artificial Analysis Engineering Index against
weighted average cost per task (read 2026-11-10; values estimated from the
chart, `*` marks the points the chart itself stars):

| Model (effort) | Engineering Index | Cost per task |
|---|---|---|
| Fable 5.2 (high) | ~69.5 | ~$6.6 |
| Fable 5.2 (medium) | ~64.5 | ~$2.75 |
| Fable 5.2 (low) | ~61.5 | ~$2.3 |
| Opus 5.5 (medium) | ~53.5 | ~$1.85 |
| Sonnet 5.5 (high) | ~46 | ~$1.3 |
| Haiku 5.5 (max)* | ~42.5 | ~$0.31 |
| Haiku 5.5 (xhigh)* | ~40.5 | ~$0.18 |
| Haiku 5.5 (high)* | ~36.5 | ~$0.12 |
| Haiku 5.5 (medium)* | ~32 | ~$0.065 |
| Haiku 5.5 (low)* | ~27 | ~$0.03 |

The rule: a role whose product is its own judgement buys score; a role that
applies a written correction, follows a written procedure or runs commands
buys the cheapest point that does the job.

| Role | Tier | Why |
|---|---|---|
| `planner`, `implementer`, `consultant`, `instrument-blindness-reviewer` | fable / medium | judgement every later phase is held to; +11 points over Opus medium for +49% a task, where Fable high costs 2.4x Fable medium for +5 |
| `planner-xhigh`, `planner-max`, `consultant-max` | fable / high | the hard triage rows and the second replan, where cheaper reasoning has failed or a wrong model costs whole sessions; rare enough that 2.4x a task is the cheapest place to buy score |
| `planner-medium`, `implementer-medium`, the driver | opus / medium | amendments and patch rounds apply a correction already written down, and the driver routes by written rules; Fable low scores 8 more for +24%, which these jobs do not need |
| `docs-sync-reviewer`, `decompile-output-guard` | opus / medium | a checklist against a diff; Haiku max was tried for one workorder and cost more than this, ran 2-5x longer and broke the R7 budget on 14 of 17 runs (§ "Haiku max reviewers, measured" below) |
| `live-operator` | opus / medium | a written live procedure; its prompts live above 100K (measured below), where Haiku bills 5x, and on its own tokens Opus costs 1.26x Sonnet for +6 Intelligence Index points (below), so not Sonnet either |
| `verifier` | haiku / medium | runs the criteria and reports what printed |
| `scribe` | haiku / low | pastes precomputed text (retired from the loop) |

Measured 2026-11-10 on every local transcript of these roles (this repo
and both sister projects; tokens as the opus/sonnet/fable runs spent them,
repriced at list):

| Role | Runs | Prompt/turn p50 / p90 / p99 | Turns > 100K | Runs touching > 100K | Sonnet 5.5 / run | Haiku 5.5 / run |
|---|---|---|---|---|---|---|
| `docs-sync-reviewer` | 919 | 43K / 86K / 126K | 4.8% | 6% | $0.237 | $0.015 |
| `decompile-output-guard` | 891 | 38K / 85K / 152K | 5.6% | 6% | $0.175 | $0.012 |
| `live-operator` | 178 | 127K / 344K / 579K | 62.7% | 78% | $2.92 | $0.60 |
| `verifier` (control, already haiku) | 2612 | 32K / 58K / 79K | 0.1% | 0% | — | $0.006 |

The two reviewers stay under 100K on 95% of their turns, and the long-prompt
card adds about a quarter to their Haiku bill, so Haiku is still about 15x
cheaper than Sonnet for them. `live-operator` lives above 100K (its p50 is
127K, peaks to 700K): Haiku would bill most of its turns at 5x and run them
in the long-context regime the reviewers avoid, for about 5x saving on a role
that spends the owner's time in the game, so it stays off Haiku. Haiku max is
used rather than xhigh because it is the chart's closest point to Sonnet high
(~42.5 against ~46) for $0.31 against $0.18 a task. Not established: whether
Haiku's findings hold up on the 5% of reviewer turns past 100K; a reviewer
miss there shows up in `--calibrate` and in the AI review that follows every
pull request, and `decompile-output-guard` has the mechanical
`decompiled_output.py` hook behind it.

**Haiku max reviewers, measured (MegaBolt's `arena-slot-table`, 2026-11-11).** The
forecast above repriced other models' token counts; Haiku spent its own, and
the forecast did not hold:

| Role | Runs | Turns > 100K | Turns / tokens vs Opus-medium average | Actual $ / run | Opus-medium $ / run (historical) |
|---|---|---|---|---|---|
| `docs-sync-reviewer` | 10 | 71% (forecast 4.8%) | 2.4x / 4.5x | $0.79 | ~$0.35 |
| `decompile-output-guard` | 7+1 | 50% (forecast 5.6%) | 2.4x / 3.8x | $0.29 | ~$0.26 |

At max effort Haiku explored instead of checking: up to 107 turns, 26M
tokens and a 423K peak prompt in one run, 10-18 minutes of wall clock per
review, and 14 of 17 runs over the R7 budget. Its long prompts put most
turns on the 5x card, so it cost more than Opus medium, not 15x less. Both
reviewers are back on opus/medium. Lesson for the next tier move: a
cheaper model is judged on the tokens *it* spends on the task, measured on
one real workorder, not on another model's tokens repriced.

**Checked against the Intelligence Index too (2026-11-10).** Artificial
Analysis's release comparison of the four models at every effort (Intelligence
Index v5.0.1 against cost per task) gives:

| Effort | Fable 5.2 | Opus 5.5 | Sonnet 5.5 | Haiku 5.5 |
|---|---|---|---|---|
| max | 65 / $26.54 | 59 / $10.04 | 55 / $10.02 | 36 / $0.41* |
| xhigh | 62 / $14.83 | 57 / $6.05 | 50 / $4.09 | 35 / $0.25 |
| high | 62 / $9.08 | 52 / $3.46 | 42 / $1.64 | 30 / $0.16 |
| medium | 56 / $3.80 | 48 / $2.45 | 31 / $0.78 | 25 / $0.09 |
| low | 54 / $3.10 | 35 / $0.98 | 26 / $0.51 | 19 / $0.04 |

Four of Sonnet's five levels are beaten on both score and cost: medium by
Haiku max, xhigh by Opus high and Fable low, max by Fable medium. Sonnet
high (42 / $1.64) is the one point nothing beats outright, and Opus medium
gives 6 more for 49% more a task. On this pipeline's tokens the gap is
smaller: repriced at list, `live-operator`'s measured runs cost 1.26x on
Opus what they cost on Sonnet (97.6% of its prompt tokens are cache reads,
which both bill at $0.20), so no agent runs Sonnet. The same table says
why some points are never used: Fable xhigh scores what Fable high does for
63% more, and Opus high is beaten by Fable low (54 / $3.10 against 52 /
$3.46), so opus/high survives only as the fallback twin of the fable
agents.

## Close points pruned (2026-11-13; superseded 2026-12-23)

Re-read against the same Intelligence Index table plus two new inputs: Fable
5.2's list price ($8 / $40 / $0.20 cache read, the same cache read as Opus
5.5, so on this pipeline's 92-99% cache-read tokens Fable costs Opus's
price plus its extra output), and Retrobench v0.4.13's binary-to-C
byte-match accuracy per model family (Fable 5.2 99.9%, Opus 5.5 98.4%,
Sonnet 5.5 84.2%, Haiku 5.5 56.9%; model-level, no effort breakdown). A
strict frontier keeps 12 of the 20 points; an operating ladder should not
visit a point that buys one or two index points for a large step in cost.
Pairs that sit close, and what each decided:

| Close pair | Score / cost | Decision |
|---|---|---|
| Opus max vs Opus xhigh | 59 / $10.04 vs 57 / $6.05 | **changed**: the fable/high fallbacks (`planner-max-opus`, `consultant-max-opus`) run opus/xhigh, not opus/max. +2 for +66% a task, neither reaches Fable high's 62, and max effort is where the measured exploration tail lives (§ "Haiku max reviewers, measured"). `planner-xhigh-opus` was already there, so all three fable/high twins are now one tier |
| Fable max vs Fable high | 65 / $26.54 vs 62 / $9.08 | not adopted for `planner-max`: 2.9x for +3, nothing measured shows a second replan failing for want of it. The report's own ladder keeps Fable max out of routing |
| Fable xhigh vs Fable high | 62 / $14.83 vs 62 / $9.08 | unchanged: dominated, never used |
| Opus xhigh vs Fable medium | 57 / $6.05 vs 56 / $3.80 | unchanged: Fable medium stays the judgement tier; Opus xhigh is only `consultant-opus`'s fallback (low volume, score-matched) |
| Opus high vs Fable medium | 52 / $3.46 vs 56 / $3.80 | unchanged: the high-volume fable/medium twins (`planner-opus`, `implementer-opus`, `instrument-blindness-reviewer-opus`) stay cost-matched at opus/high, so a lapsed license does not raise the bill |
| Fable low vs Fable medium | 54 / $3.10 vs 56 / $3.80 | unchanged: -18% a task for the roles every later phase is held to; one lost round costs more. Candidate for `--calibrate` |
| Fable low vs Opus medium | 54 / $3.10 vs 48 / $2.45 | unchanged for the written-procedure roles (amendments, patch rounds, driver, checklist reviewers, `live-operator`): equal cache-read price makes the real gap smaller than 27%, but these jobs have shown no need for the score. Next candidate if `--calibrate` shows patch rounds failing |
| Opus medium vs Sonnet high | 48 / $2.45 vs 42 / $1.64 | unchanged: same cache-read price, so no agent runs Sonnet. Retrobench also puts Sonnet 13-16 points under Opus and Fable on decompilation, which every Ghidra-reading role does |
| Haiku max vs Haiku xhigh | 36 / $0.41 vs 35 / $0.25 | if a role ever goes back to Haiku, xhigh, not max. Haiku stays off every Ghidra-reading role (56.9% on Retrobench) |

Every agent on `fable` keeps an `-opus` twin at the opus tier it replaced
(`fallback:`, and the `|` half of an `effort-variants:` entry), spawned once
when fable is unavailable. Opus and sonnet agents have no twin. The chart's
cost per task is mostly output and thinking; here 92-99% of tokens are
cache reads, so the real gaps between models are smaller than the chart's
(§ "Where Opus 5.5 fits"), and `--calibrate` per role and model is what
should move a tier next.

Fable everywhere (2026-11-10, while the owner had a free Fable token reset)
lasted one session and was reverted the same day to this table.

**Fable left this pipeline on 2026-10-05**, when the owner's license
stopped carrying it, and **came back on 2026-11-09** (the owner's call,
for Fable 5.2 through the `fable` alias): what ran opus/max (`planner-max`,
`consultant-max`) now runs fable/high, and what ran opus/high (`planner`,
`implementer`, `instrument-blindness-reviewer`) runs fable/medium. Every
other tier is unchanged. Each of the five keeps its old opus tier as a
generated twin (`planner-opus`, `planner-max-opus`, `implementer-opus`,
`consultant-max-opus`, `instrument-blindness-reviewer-opus`) that the driver
and `workorder-rounds.js` spawn once when a fable spawn fails for its model,
so a lapsed license costs one failed spawn, not a stuck pipeline. A source
names its variants' models in `effort-variants:` (`max=fable/high|opus/xhigh`:
level, its model/effort, its twin) and its own twin in `fallback:`. Not
measured: `--calibrate` will say whether fable at one effort level down
earns its price. `workorder_audit.py` has no Fable 5.2 price row yet (the
price was not in the `claude-api` model table on 2026-11-09), so those
transcripts go unpriced until one is added to `MODEL_PRICES`.

**Where Opus 5.5 fits (2026-09-22).** `opus` resolves to Claude Opus 5.5; it
did so already for the last sessions of the calibration set, with no file
changed. What it changes is the price, and price is what the tiers were
chosen by. List prices per million tokens (input / output / cache read):

| Model | In | Out | Cache read |
|---|---|---|---|
| Fable 5.1 (`fable`) | $10 | $50 | $0.25 |
| Opus 5.5 (`opus`) | $4 | $20 | $0.20 |
| Opus 5 (was `opus`) | $5 | $25 | $0.50 |
| Sonnet 5.5 (`sonnet`) | $2 | $10 | $0.10 (recorded here as $0.20 until 2026-12-23) |
| Sonnet 5 (was `sonnet`) | $2 | $10 | $0.20 |
| Haiku 5.5 (`haiku`), prompt ≤ 100K tokens | $0.10 | $0.50 | $0.01 |
| Haiku 5.5 (`haiku`), prompt > 100K tokens | $0.50 | $2.50 | $0.05 |
| Haiku 4.5 (was `haiku`) | $1 | $5 | $0.10 |

92-99% of every role's tokens here are cache reads, so for this pipeline
Opus 5.5 costs about what Sonnet 5 does, and 40-60% less than Opus 5 did:
the 20 Opus 5 drivers and the Opus-5 planners of the calibration set would
have cost about half as much. Hence:

- **implementer → `opus`.** Measured on the 22 sessions: Sonnet 5
  implementers averaged $4.65 a run with a tail to $18.90 (p90 46.8M tokens,
  max 78.9M — the runs that hit round caps); Opus-tier ones used 36% fewer
  tokens on average (11.2M against 17.4M) while carrying the hard triage
  rows, and the four Opus 5.5 runs averaged $4.82. Same money, no tail.
- **planner, consultant, instrument-blindness-reviewer stay `opus`**, now
  cheaper. Until 2026-10-05 `fable` kept the two hard triage rows plus the
  second replan; those are now `planner-xhigh` and `planner-max`.
- **amendment planner → always `planner-medium`** (with `model: opus` passed
  explicitly until 2026-11-10; now its own pin, opus/medium, which R27 checks).
  An amendment planner always runs as planner-medium, never escalated.
  It applies one correction someone already stated, so the replan ladder
  does not reach it: spawn it as `planner-medium` whatever `planner-tier=`
  the State records. In the 18 sessions after 2026-10-02 one amendment ran
  fable because the driver carried an escalated tier over; fable planners
  averaged 8.49M input tokens a run there. `workorder_audit.py` R27
  (`amendment-tier`) fails an `amendment:` planner whose transcript ran
  fable or that ran as `planner-xhigh`/`planner-max`, and
  `workorder-rounds.js` spawns its own amendments as `planner-medium` with
  `model: 'opus'`.
- **Reviewers, live-operator and the docs row → `opus`/`medium`
  (2026-10-06, sister-project #436).** Until then the reviewers
  (`docs-sync-reviewer`, `decompile-output-guard` and two the port dropped)
  and `live-operator` ran sonnet/high, and the docs triage row's implementer
  ran `sonnet`. Artificial Analysis's Intelligence Index against cost per
  task (read 2026-10-06) puts Opus 5.5 ahead of Sonnet 5.5 at every effort
  level for about the same price: Opus medium about 51 at $1.40 a task,
  Sonnet high about 47 at $1.10, Sonnet xhigh about 52 at $2.75 against Opus
  high's 53.5 at $1.85. That benchmark prices mostly output and thinking;
  here 92-99% of tokens are cache reads at $0.20 on both, so the model step
  costs less still, and effort is what moves the bill, hence `medium`
  rather than the `high` they had. On the calibration set's tokens Opus 5.5
  costs the reviewers about 1.2× what Sonnet did. No reviewer finding was
  ever measured as missed on `sonnet`, so this is a capability bet chosen
  from a benchmark, not a measured fix; `--calibrate` will say whether it
  holds.
- **verifier and scribe stay `haiku`, now with an effort pinned
  (2026-10-08).** They run commands and paste text. Haiku 5.5 (released
  2026-10-07) honours `effort` where Haiku 4.5 ignored it, so an unpinned
  one would run at the driver's level: `verifier` is pinned `medium`
  (Haiku 5.5's own default; a false verdict costs a round, and at about
  $0.02 a run the step down to `low` saves nothing worth that), `scribe`
  `low` (it pastes precomputed text). Haiku 5.5 bills a turn whose prompt
  is over 100K tokens at 5×, and both stay under it: on 87 sessions since
  2026-09-22 the verifier's p90 prompt was 64K with no turn over 100K, the
  scribe's 70K with 1%. Repriced on those tokens a verifier run costs
  about $0.02 against $0.55 on Opus 5.5. Not moved to Haiku: the
  reviewers, live-operator, planner and implementer. Artificial
  Analysis (read 2026-10-08) puts Haiku 5.5's best Coding Agent Index (41,
  at `xhigh`; `max` scores 36 at four times the cost) below Sonnet 5.5 at
  `low` (42), and its Intelligence Index at `xhigh` (41) well below Opus
  5.5 at `medium` (51); those roles' prompts also sit mostly over 100K
  (implementer and planner 67% of turns). The `haiku` alias still
  resolved to Haiku 4.5 on 2026-10-07; it moves by itself.
- **Effort.** Opus 5.5 defaults to `medium` and thinks more per turn than
  Opus 5 at the same level; `high` is pinned for the phases that carry long
  agentic work and `xhigh` for the one narrow question `consultant` answers.
  `medium` is used where the correction is already written (amendments,
  patch rounds) or the change is docs only, and `max` only where cheaper
  reasoning has failed twice. None of these levels is measured yet:
  `tools/workorder_audit.py --calibrate` reports per role, model *and*
  effort, so the next recalibration says whether they hold.

`tools/workorder_audit.py` prices every transcript at these rates
(`MODEL_PRICES`), so a report's cost line tracks a tier change without anyone
redoing this arithmetic.

**Tier aliases, not pinned version IDs.** `opus` names the tier, not a
version. Pinning `claude-opus-5` across eight files buys reproducibility this
pipeline doesn't need (a broken model fails a *test*, not a review) and costs
a stale-ID sweep every generation — not the `*Rva*` case from `AGENTS.md`,
since an alias is a documented moving pointer, not a silently-drifted
constant.

**When to reach for `planner-xhigh` or `consultant-max` yourself,** beyond the
automatic escalation above (these were the reasons to reach for `fable`):

- The plan must establish an **unknown** game mechanism, not verify a
  suspected one — the "which of 34 candidates does X" shape, where a wrong
  mechanism model has cost whole sessions rather than one round.
- The change falls in the class `AGENTS.md` § "Don't Suspend the Game's Own
  Runtime" warns about — the failure mode inverts, and the blast radius is the
  player's session.

Not on a routine change, or the implementer or a reviewer — those run at high
volume, where more thinking per turn is real money for no measured gain —
and not as the default planner, which is 22% of spend already.

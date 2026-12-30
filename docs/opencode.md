# OpenCode in Vonk

Start with `/vonk` for general requests. The [project profile](../opencode.jsonc) hides unrelated skills and blocks the Herd, Playwright, Toolbox and Sequential Thinking servers here. Other projects keep their own configuration. Rust work starts with `rust-skills`; the [routing table](../AGENTS.md#maintenance-skills) maps engine problems to repository skills.

## Workflows

| Example | Result |
|---|---|
| `/vonk/plan Add an undoable road edit` | Read-only design, compatibility risks and acceptance tests |
| `/vonk/build Fix route invalidation after road removal` | Implementation, regression test and verification |
| `/vonk/review staged changes` | Findings and missing tests |
| `/vonk/audit vonk-physics` | Production readiness by criterion |
| `/vonk/crate Add a reusable calendar for two games` | Ownership check, registration and implementation |
| `/vonk/game Design a railway dispatch game` | Design only; request a build for a playable game |
| `/vonk/docs vonk-terrain` | Documentation and checked examples |
| `/vonk/verify --consumers vonk-recording` | Preview followed by verification |
| `/vonk/release vonk-core` | Readiness assessment without publishing |
| `/vonk/cleanup old replay references` | Evidence and proposed removal order |

Use one agent by default. For independent review, explicitly request `vonk-architect` and `vonk-reviewer` with the same diff. Both have edit and shell denied. Assign disjoint test files to `vonk-tester` and Markdown to `vonk-documenter`. The parent handles Rust source, manifests, commands and verification. These permissions constrain built-in tools; review any additional MCP tools before relying on isolation.

## Verification

From the repository root, use Bash, Git, jq and the workspace Rust toolchain. `--dry-run` reads local metadata and Git state and prints the commands. Execution stops at the first failure.

```sh
bash scripts/check-opencode.sh
bash scripts/verify.sh --dry-run --changed
bash scripts/verify.sh --package vonk-math --test lib
bash scripts/verify.sh --package vonk-core --features session
bash scripts/verify.sh --consumers vonk-recording
bash scripts/verify.sh --workspace
bash scripts/verify.sh --release
```

- `--changed` (default) includes staged, unstaged and nonignored untracked paths relative to HEAD. A clean tree exits immediately. Package changes use [CI scope](../.github/ci/scope.sh) for transitive consumers. Shared paths select workspace checks. Use `--consumers NAME` to include isolated package runs for mixed changes or committed work.
- `--package NAME` runs package tests including doctests. `--test TARGET` limits it to a registered test. Use `--features a,b` with a package or consumer root for an explicit feature combination. Without a target this adds no-default, selected and all-feature tests for that owner. Repeat for other relevant combinations. Check gated examples separately.
- Consumer and workspace checks include formatting, test registration, architecture, checks, lint, workspace tests, doctests and strict docs. Recording coverage includes SQLite when selected. Release adds CI quality and dependency scripts, requiring their tools. This local run leaves platform matrices, API baselines, version selection and publishing to their separate workflows. See [CI](../.github/CI.md).

## Measure changes

`bash scripts/opencode-metrics.sh 5` uses the local OpenCode API and jq. It selects up to 20 recent root sessions for this exact directory, omitting the current session when its ID is available. The first columns show session-wide token counters. The remaining columns sample at most 100 recent assistant messages per session. Tool seconds sum completed calls, including overlapping work. Repeats count identical tool names and inputs after their first occurrence. No message bodies or tool inputs are printed or saved by the script.

Compare similar tasks and check quality before changing models or plugins. For example, repeat a read-only audit against the same revision with one setting changed. Compare missed findings, time, repeats and input tokens. Rechecking after an edit can be necessary; reuse prior results only while fresh. These counters cannot attribute savings to a particular plugin.

## Routing checks

For a read-only smoke test, ask `/vonk/plan` to investigate each case. Check that the first skill and proposed fixture match:

| Case | Expected skill and evidence |
|---|---|
| Heights disagree across a negative chunk boundary | `vonk-terrain`: shared seed and coordinates |
| A closed road still appears in cached trips | `vonk-navigation`: fresh trip comparison |
| Conversion loses input when output storage is full | `vonk-economy`: both balances before and after |
| Splitting a junction invalidates an unrelated segment | `vonk-networking`: retained handle lookup |
| Rotated preview disagrees with snapped construction | `vonk-placement`: compare transformed cells |
| Is a package ready for production? | `vonk-quality`: evidence matrix and unknowns |

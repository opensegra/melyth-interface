# Workflow

## Git and PRs

- Remote `https://github.com/opensegra/melyth-interface.git`; the engine is `opensegra/melyth`, checked out at `../melyth-engine`. Branch from `origin/main` in a worktree.
- Commits and PRs: no `Co-Authored-By`, no mention of AI or Claude. Stage by name or `git add -u`; never
  `git add -A`, never a bare `git stash`.
- Push after every batch that checks clean. Never rebase a pushed branch; merge `origin/main` into it.
- `tools/githooks/pre-push` refuses a push whose touched crates fail clippy or that fails an architecture gate of the
  engine beside this checkout. Switch it on once per clone: `git config core.hooksPath tools/githooks`.
- The PR body has What, Why, Searched, Verified, Cost, Gate and `Changed crates:`. Verified states the exact
  pass and fail counts with the command that produced them.
- PRs are squash-merged by the person. Never merge.

## Issues

- A commit that finishes an issue says `Fixes #N`; a partial step says `Part of #N`.
- GitHub closes issues only from the PR body. The body carries one `Closes #N` line per finished issue,
  built from `git log origin/main..HEAD | grep -o 'Fixes #[0-9]*'`.
- An issue is done only when its `../melyth-engine/handbook/done-when/<N>.toml` bullets hold (`../melyth-engine/tools/bin/step done <N>`).
- After a merge, confirm each issue reads CLOSED. Close any that stay open by hand ("Fixed in #PR (sha)")
  and set the issue's state in `../melyth-engine/tools/blender-inventory/arrivals.toml`.
- Read an issue's newest comment before working on it; it is the state. Record findings on the issue.
- The moment an issue is done on the working branch (its test passes there), write it into the issue's
  description: a first line `**State:** done on <branch> (PR #N), <date>; test <name>`. Read that line
  instead of checking the issue again; never re-verify an issue that carries it.

## Decisions

- Every why is a decision entry (`.claude/rules/handbook.md`). Claim IDs from a block in
  `../melyth-engine/handbook/decisions/id-blocks.toml`, and add the branch name to the block's `branches`.

## Machine (8 GB Mac)

- `-j 2`. Each worktree has its own `target/`; never share one between checkouts (#2357).
- One cargo per target directory: run `pgrep -fl bin/cargo` first. A check that looks stalled is queued;
  never start a second copy.
- Run `df -h .` before a build. Under 14 GB, run `cargo run -q -j 2 -p build-slot -- --prune 8192`.
- Run long work with `run_in_background`. Never poll with `sleep`.
- App copies: `open -j -g -F -n`, never brought to the front, quit by their own pid.
- Never touch another session's worktree or process.

## Context economy

- Every call re-reads the whole context. Send independent reads, searches and slices in one message or one
  shell command.
- Find a file with `../melyth-engine/tools/bin/where <terms>` before any Grep or Read.
- Keep tool output short: grep, tail and counts, never whole diffs or logs.
- Scale a screenshot before reading it (`sips -Z 1400`).
- Write a measurement down once (in the PR, the issue or `.handoff.md`) and read it back; never re-derive it.
- Past 350 K of context, write `.handoff.md` in the worktree (not committed): the step, the steps left,
  branch and last pushed commit, files in progress, figures with their commands, failing tests, decisions.
  Message every other session running on the same work (SendMessage to its name) with the note's path and
  the state it needs. Push, then keep working in the same session. Hand over to another session only when
  the person says so.

## Truth

- Every record is a claim: an issue's text, a note, a PR title, your own earlier statement. Verify it
  against the tree with the cheapest check (`git merge-base --is-ancestor`, `rg`, `git ls-tree`, the test body).
- Reproduce a mismatch against the reference before changing Melyth (`reference-probe` skill). Never tune
  a test to Melyth's output; correct it to the reference.
- A verified memory, performance or logic defect in the reference is never ported. Melyth does better,
  with a decision entry.
- A gate weaker than its rule is fixed first (decision entry and test) and never reported as a pass. Never
  shape code to pass a scanner.
- Generators are code. Name every generator that writes the files a change touches, change it with the
  code, and pass its `--check`. A hand edit to generated output is a defect.
- A mechanical sweep is matched on tokens and paths, never bare names. Count its changes, read a sample,
  then run clippy on everything it touched (`melyth-errors` skill, E-8 to E-13, E-32, E-34).
- Size is never a reason to stop or to report "not started". Split the work and continue. Ask only at a real
  design fork, naming the option the rules point to.

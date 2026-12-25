# Contributing

Thank you for helping. You cannot build the app without the engine, which is not public, so small and well explained changes are the easiest to accept.

## Before you start

- Look for an open issue. For anything larger than a small fix, open one and wait for an answer before writing code.
- Report a security problem privately, as [SECURITY.md](SECURITY.md) says.

## Rules for a change

1. One issue, one branch from `main`, one pull request.
2. Change only what the issue needs.
3. A bug fix comes with a test that fails without it.
4. Use full words in names. Avoid `helper`, `data`, `result`, `value` and `item`, and single letters.
5. Write no comments that explain code. Record the reason for a choice in `handbook/decisions/`.
6. Keep each source file under 1,000 lines, and use no `unwrap` or `expect` outside tests.
7. Panels and menus are tables, not code. Add a row to a table where one exists.
8. Do not copy code, icons or text from another project unless its licence allows it here. Say in the pull request where it came from.

`CLAUDE.md` and `.claude/rules/` hold the full working rules, including the speed limits each interaction must meet.

## Pull requests

Say what changed, why, and what you checked. If you could not build it, say so. A maintainer builds it, runs the tests and merges it.

## Licence of your work

You keep the copyright in your work. By opening a pull request, you agree to license it under the GNU General Public License, version 3 or later, with the extra permission in [LICENSE-EXCEPTION.md](LICENSE-EXCEPTION.md), and you confirm that you have the right to do so.

You also allow Opensegra to publish your contribution under other terms, including in paid versions of Melyth. The version published here stays under the licence above.

Sign each commit with `git commit -s`. The added line states that you accept the [Developer Certificate of Origin](https://developercertificate.org) and the terms in this section.

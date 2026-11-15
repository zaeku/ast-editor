# Agent Guidelines

Rules for an agent working on ast-editor. Read `README.md` first for what the
product does.

**Terms.** *Line id* is the `n#hash` pair a tool prints beside a line. *Session*
is the cached database that maps a file's lines to their ids. *Grammar* is a
tree-sitter parser compiled into the binary. *Script* is the edit-directive
format `ast-editor edit` reads from stdin. *Tool* is one of the five the binary
serves: `inspect`, `outline`, `view`, `edit`, `create`.

## Three layers

Ask which layer a change belongs in before you make it.

| Layer | Holds | Changes |
|---|---|---|
| This one | The implementation and the documents it publishes | Per work item |
| `decisions/` | The rules that stand, and the fences that fail when the code breaks one | When a rule does |
| `kanban/` | What is next | Hourly |

The other two are ignored here, carry their own history, and are not published
with this repository. A clone is the code layer alone, so a `D-…` id in a
comment names a rule the reader cannot look up. Write the sentence around such
an id to carry its reason by itself.

## Where code goes

New work joins the file whose subject it already is. Five files under
`src/tools/` are shared: `session_db.rs` owns the line-id store and everything
keyed on it, `buffer.rs` owns a file's lines in memory and the edits applied to
them, `repository.rs` owns the trait every tool reaches the store through,
`formatter.rs` owns what output looks like, and `metadata.rs` owns every string
the binary prints.

CodeGraph's `no covering tests found` is wrong here whenever the cover is in
`cli_tests.rs`: that suite drives the binary as a subprocess, which leaves no
call path for the index to follow.

Those first three depend in one direction — `repository.rs` on `buffer.rs` on
`session_db.rs` — and a use that points back is a sign the new work belongs in
the file it wanted to reach up to.

## Decision layer

Read `decisions/AGENTS.md`, and `decisions/SPEC.md` §7 and §12, before you add a
decision or a fence.

**Move a rule there when a check can reach it.** A rule in this file is a rule
someone has to remember. A decision in `live/` with a fence in `fences/` fails a
check when it is broken. This file should end up holding only what no check
reaches.

**Ask also whether the code layer could be rebuilt without the rule.** A rule
that would have to be rediscovered belongs there whether or not anything can
execute it. §4 provides `fence: none` with `verified:` for that case.

## Board

Run `kanban-md board` from the repository root. `kanban/` holds what is next
rather than what is true.

**Stand a rule's fence up before working a card that changes that rule.** The
card is done when the fence passes, not when the code compiles.

**Keep a finding off the board.** What was measured goes in a commit, and what
the project now holds true goes in `decisions/`. The board holds only what has
not been done yet.

**Give a waiting card its condition.** Work that could plausibly happen sits in
`backlog` with `--block` carrying the condition that would make it worth
scheduling, so `kanban-md list --blocked` is the list of things nobody has
committed to. Unblocking one says its condition is met. Keep no second list of
ideas anywhere.

**Send an idea you refuse outright to `decisions/` as a proposal, not to the
board.** Reject it there in the next change, which leaves a tripwire watching
for the code drifting into it.

## Generated documents

`just doc` renders `README.md` and `agent_skill/references/api_specification.md`
from `agent_skill/doc_templates/*.tpl.md`. Edit the template.

## Toolchain

Do not install a program globally to make a task work. Add it to the flake that
needs it, so the next reader gets it. Run `direnv allow` once: `.envrc` enters
the shell `flake.nix` declares, and points `CARGO_HOME` at `.cargo-cache/`
inside the tree.

`just` is the task list: `just build`, `just test`, `just lint`, `just doc`,
`just install`. Read `justfile` before adding a step elsewhere.

## Version control

All three layers are Jujutsu colocated with Git, so `jj` and `git` both work in
each, and a `jj` command acts on the layer whose root you are standing in. Read
the
[`use-jujutsu-safely`](https://github.com/zaeku/skills/tree/main/plugins/version-control/skills/use-jujutsu-safely)
skill before an unfamiliar `jj` command. Measured on jj 0.45.1.

**Record finished work with `jj commit -m`, not `jj describe`.** `jj commit`
describes `@` and opens a new empty change, so the next edit lands somewhere
new. `jj describe` leaves `@` described, and the next edit amends the change
just described — which is how two unrelated changes end up in one commit. Use
`jj describe -r <id>` to correct a description, or to describe a change that is
not `@`.

`jj commit` takes no `--stdin`, so a message with prose in it goes in as
`-m "$(cat <file>)"`. Command substitution is not rescanned, so backticks and
`$` inside the file are left alone; writing the same prose inline between double
quotes would run it.

**`jj describe` on a change that already has one replaces it silently.** Read
`jj log` first, and resolve a revset to a commit id before passing it to `-r`.

**Let the push sign.** `master` on the remote requires a signature, and signing
each commit as it is made puts a hardware approval in the middle of every
change. `revsets.git-sign-on-push` moves all of it to the push: set it once per
clone with `jj config set --repo revsets.git-sign-on-push '~signed() & mine()'`,
and `jj git push` signs the commits it is about to send, in a separate operation
before it sends them. The default is `none()`, and the setting lives under
`~/.config/jj/repos/` rather than in the repository, so a fresh clone starts
without it. One approval per commit that leaves, and none while you work.

**It leaves `@` alone, which is the point.** A push sends what the remote does
not have, and `@` is never part of that, so the push does not sign it. That
matters because `signing.behavior` is `keep`, every `jj` command rewrites `@`,
and a rewrite preserves the signature by asking for it again — a signed `@`
turns `jj status` into a hardware prompt. So never sign `@` by hand. The older
sequence was `jj sign`, then `jj unsign -r @`, then push; use it only where
`revsets.git-sign-on-push` is unset.

**Write a change description from what the change does, not from what it was
for.** A description is true of the diff or it is false, and whoever reads one
is choosing not to read the diff.

**Do not discard existing changes.** They belong to the user unless a task
identifies them as agent changes.

## Language

Write documentation, project artifacts, code comments, and change descriptions
in English. Reply to the user in the language of their prompt.

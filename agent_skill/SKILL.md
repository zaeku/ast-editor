---
name: ast-editor
description: >
  Edits lines by id, validated as one transaction, and answers structural queries with Tree-sitter. Reads files a parser rejects. Invoked as the `ast-editor` command.
---

# AST-based Code Editor and Inspector Skill

Edits any text file line by line, and answers structural queries and syntax
checks for the languages it carries a grammar for, which `--version` lists.

## 🚀 Invocation

Run the `ast-editor` command with a tool name, a path, and the tool's own
parameters as options. Paths are relative to the working directory:

```bash
ast-editor view src/config.rs 40,80
ast-editor inspect src/config.rs --template functions
ast-editor --help
```

A tool is named by any unambiguous prefix, so `ins` is `inspect` and `cr` is
`create`. A line range can follow the path the way `sed -n '40,80p'` takes one:
`40,80`, `40` alone, `40,` to the end, `,80` from the start. The
`--start-line` and `--end-line` options mean the same thing.

`view` takes several paths and answers with one block per file, followed by a
`json` block whose `files` array carries each file's own metadata under its
`filepath`. One path answers as it always has.

The options are the schema. Pass any parameter `ast-editor skill api` lists as
`--kebab-case`. A boolean option takes `--flag`, `--flag false` or `--no-flag`.
A shape no option can carry, such as an array of edits, goes in as
`--json '{...}'`; a whole argument object still works as one JSON string.

**Editing uses a script, not JSON.** What `edit` reads depends on the options it
was given:

- `-s <script>` → the script is that argument. Use it where a harness approves
  a command by name and a `<<` redirection breaks that approval.
- No option says what to change → the script on stdin does.
- `--apply <preview_id>` or `--json '{"edits":[...]}'` → `edit` does not read
  stdin at all.

Write one directive per line, and fence each payload with three or more
backticks. The opening fence goes at the end of the directive line or alone on
the line below it. If the payload itself contains a line of three backticks, open with
four: the closing fence must be at least as long, exactly as in Markdown. Code
goes in as written — no quoting, no `\n`, no escaping of any kind:

```bash
ast-editor edit /abs/path/file.rs <<'EOF'
replace 2#0759 ```
    let msg = format!("can't parse {:?}: {}", path, err);
```
replace 5a#7788,6b#99aa ```
    fn replaced() {
    }
```
delete 7c#aabb
EOF
```

An address is one id, or `<start_id>,<end_id>` for a span — the comma `view`
reads in `40,80`. Directives taking a payload: `replace`, `insert_after <id>`,
`insert_before <id>`, `append`, `prepend`. Directives taking none: `delete`,
`move <address> before|after <dest>`. `replace`, `delete` and `move` take a
span; the rest act at one line.

Add `--dry-run` after the file to see what a batch would do without writing it.

An edit is parsed before it is written and a result that does not parse is
refused. The check is a parser's opinion and tree-sitter is sometimes wrong
about valid code, so nothing it refuses is thrown away: a refusal names the
batch it kept, and `--apply <preview_id>` commits it if you judge the parser
wrong. Disagreeing costs one call rather than the work.

Within one batch, do not target a line an earlier directive changed. The id
carries that line's content hash, so it no longer matches and `edit` refuses
the whole batch.

Failures go to stderr with a non-zero exit status, so a response says nothing
about having succeeded. A field appears when it has something to say: a
`status` names a state that is not plain success, such as an `edit` `saved`
past a validation it failed; `syntax_valid` is `null` where no grammar covers
the file, so the edit was written without being checked at all; and a
`message` or a `warnings` array carries what was worth saying.

A list of lines — the ones `view --only-ids` reads, `create` writes or `edit`
writes — comes in a `text` block of its own, one `<id>|<line>` row per line in
file order, so the id and where it landed arrive together and a following edit
needs no second read.

A `renumbered` array holds one entry per run of lines that an edit left at a new
number, `{"range": [first_id, last_id], "line_numbers": [first, last]}`. The
lines inside a run are
contiguous and in order, so its two ends give the number of every line between
them. A `delete` writes nothing, so it answers with no rows block, only the run
that moved up into the hole.

When `view`, `edit`, `inspect` or `outline` finds the file changed outside the
tool since it was last read, a `changed_outside` object says what that did to the ids. `refused_ids` lists
every id an edit would now refuse. `read_again` lists ranges in the form `view`
takes, such as `"5"` or `"8,9"`, holding lines whose ids are not yet seen. The
two lists do not pair up. Ids that kept their line are not listed; they resolve
wherever the line went.

**A response is a sequence of fenced blocks**, named by what they hold: the
file's own language for code, `diff` for a diff, `json` for the data. So code
arrives unescaped and the data is still machine-readable:

````bash
ast-editor view src/config.rs | awk '/^```json$/{f=1;next} /^```/{f=0} f' | jq .ids
````

A fence is longer than any run of backticks that starts a line inside it,
which is the rule the edit script reads. Two cases follow:

- A `json` block is always exactly three, since no line of JSON can begin with
  a backtick. The pattern above is an exact match for one.
- A code block holding a markdown file can be longer. Match a run of three or
  more, or take everything between the first fence and the last.

Five tools, narrowing by scale: `outline` reads a whole file, `inspect` finds
a block in it, `view` reads that block's lines, `edit` changes them, and
`create` makes a file that does not exist yet. `create` refuses a path that
does exist, so an existing file is only ever edited:

```bash
ast-editor create src/new.rs <<'EOF'
fn main() {}
EOF
```

Without `--content`, stdin is the file's text, the way `cat >` takes it.

This document and its references are carried inside the binary, so they are
readable wherever it is: `ast-editor skill` prints this page, `ast-editor skill
api` the full parameter reference rendered from the live schemas, and
`ast-editor skill <topic>` any of the rest — `--help` lists them.
`ast-editor --version` reports the grammar set the binary is paired with, which
is the first thing to check when a file will not parse.

---

## 🔎 Finding What to Edit

You never need a line number, and never need `grep` first. Three ways in, all
returning the line ids `edit` takes.

**By file** — `outline` lists what the file declares, which is the first look
at one you have not read:

```bash
ast-editor outline src/config.rs
# → outline[].signature with start_id / end_id and line ranges
```

Pass `--sexp` instead to get the whole parse tree, which is what a custom
`inspect` query is written against.

**By content** — `view` takes a `query`, a regular expression, with optional
`context_lines`. Search with it rather than by piping the output to `grep` or
`rg`. `view` matches the query against the file's own lines, while a pipe sees
the printed rows: there the id prefix defeats `^`, and a wrapped line hides a
match that straddles the break. `(?i)` at the front ignores case, and
`--fixed-string` takes the query literally.

```bash
ast-editor view src/config.rs --query grammar_for_extension --context-lines 2
ast-editor view src/config.rs --query '^\s*pub fn' --context-lines 0
```

**By structure** — `inspect` searches, so give it a `query` or a `template`;
called with neither, it says to run `outline` instead. Its matches carry
`start_id` and `end_id`, so the next call can replace a whole definition:

```bash
ast-editor inspect src/config.rs --template functions
# → matches[].start_id / end_id
ast-editor edit src/config.rs <<'EOF'
replace <start_id>,<end_id> ```
    …
```
EOF
```

An empty `matches` therefore always means the search found nothing, never that
nothing was asked for.

`view` puts the id on the line it names — `<id>|<line>: <text>`, padded so the
ids, the numbers and the text each stand in one column. Nothing has to be
cross-referenced against a table, and the text column shows a line's own
indentation. `view` breaks a line too long for one row at a fixed count of
characters onto `│:` and `└:` rows; those rows join back to exactly what the
file holds, because the break adds and removes nothing. `--only-ids` drops the
text and prints `<id>|<line>` alone, one row per line.

---

## 🌟 What a Line Id Holds

1. **After an edit, do not read the same lines again.** The ids you already
   hold still address them. An edit mints ids for the lines it writes and
   leaves every other id alone, so re-reading a file you just edited buys
   nothing and costs a call:

       before   1#fe05  2#ad78  3#b802  4#9f8f
                        insert_after 2#ad78
       after    1#fe05  2#ad78  6#7722  3#b802  4#9f8f

   The number locates the line and the hash guards its content, which is why
   `3#b802` still names the line it named before, at a line number one
   further down.
2. **An id stays valid while its line is unchanged.** It survives edits
   elsewhere in the file, restarts, and reformatting by an external formatter,
   so an id held from an earlier turn still edits the line it named. An id
   whose own line changed underneath is refused, never applied to whatever
   sits there now.
3. **`--dry-run` answers with the diff and the syntax result an edit batch
   would produce, and writes nothing.** A batch that validates also mints a
   short `preview_id`. Pass it back with `--apply` and the same file to commit
   that exact batch without resending the script:

   ````bash
   ID=$(ast-editor edit src/config.rs --dry-run < edits.txt |
        awk '/^```json$/{f=1;next} /^```/{f=0} f' | jq -r .preview_id)
   ast-editor edit src/config.rs --apply "$ID"
   ````

4. **`edit` writes Markdown, text and configuration files with a warning
   rather than rejecting them**, and applies edits to a language it has no
   parser for.

---

## 🧭 Reference Index

Each reference is a command, so it is readable wherever the binary is. Load
only what the immediate task needs.

```bash
ast-editor skill api      # every tool and parameter, from the live schemas
ast-editor skill usage    # editing workflows: resync, spans, long lines
```

S-expression queries per language:

```bash
ast-editor skill rust        ast-editor skill go
ast-editor skill python      ast-editor skill swift
ast-editor skill javascript  ast-editor skill shell
ast-editor skill nix         ast-editor skill markup
```

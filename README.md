# dstat-lines

Count added and removed lines between two files, without pulling in a diff crate.

```sh
$ dstat before.txt after.txt
+7 -3 (118 unchanged)
```

## How it works

The two files are split into lines and compared with a longest common subsequence table. Anything in the right file with no LCS partner counts as added; anything left over on the left side counts as removed. The LCS length is the unchanged count.

Two consequences worth knowing:

- This is a line comparison, not a patch. Move a block and it shows up as removed plus added.
- Lines are compared verbatim, so trailing whitespace matters.

## Options

| Flag | Effect |
| --- | --- |
| `-h`, `--help` | print usage and exit 0 |
| `--` | ignored, kept for muscle memory |

Exit codes:

| Code | Meaning |
| --- | --- |
| 0 | comparison printed |
| 2 | wrong number of operands |
| 3 | a file could not be read |

## Output format

One line, three numbers:

```
+<added> -<removed> (<unchanged> unchanged)
```

The unchanged count is the LCS length. `added + unchanged` equals the line count of the right file, `removed + unchanged` the left.

## Project layout

```
src/main.rs    argument handling and file reads
src/diff.rs    LCS table and DiffStat
src/report.rs  output formatting
src/error.rs   DstatError and exit codes
```

## Development

```sh
cargo test
cargo check --all-targets
```

## Limits

Memory use grows with the product of the two line counts, so a pair of 20k-line files allocates a 400M-cell table. Fine for source files, not for logs. Non-UTF-8 input is rejected with exit code 3.

## License

MIT.

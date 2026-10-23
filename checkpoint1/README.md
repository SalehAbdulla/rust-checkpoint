# Checkpoint 1 — local practice

Local mirror of the **Checkpoint 1** exercises from
<https://rust-checkpoints.appsyss.com>, with the same test cases the checkpoints run.

Checkpoints 2, 3 and the final checkpoint live in `checkpoint2/`, `checkpoint3/` and
`checkpoint4/`. Exercises that a later checkpoint reuses are also **copied there**, so each
checkpoint folder holds every exercise of that checkpoint — its README table lists them all.
The copies are identical and independent, so editing one does not change the others.

Each exercise is its own Cargo crate:

```
checkpoint1/
└── level{N}/
    └── {slug}/
        ├── Cargo.toml
        ├── README.md          # the subject/instructions
        ├── solution.rs        # reference solution (not compiled)
        ├── src/
        │   ├── lib.rs         # write your solution here
        │   └── main.rs        # the "usage" example from the subject
        └── tests/
            └── {slug}_test.rs # the checkpoint test cases
```

## Running the tests

```console
$ cd checkpoint1/level2/reverse_it
$ cargo test
```

Run every exercise in one go:

```console
$ cd checkpoint1
$ for d in level*/*/; do (cd "$d" && echo "== $d" && cargo test -q); done
```

## Exercises

| Level | Exercise               | Kind | Tests | Status |
| ----- | ---------------------- | ---- | ----- | ------ |
| 1     | `matrix_multiplication`| lib  | 3     | ✅ passing |
| 1     | `min_and_max`          | lib  | 1     | ✅ passing |
| 2     | `modify_letter`        | lib  | 4     | ✅ passing |
| 2     | `reverse_it`           | lib  | 1     | ✅ passing |
| 2     | `smallest`             | lib  | 4     | ✅ passing |
| 3     | `counting_words`       | lib  | 6     | ✅ passing |
| 3     | `inv_pyramid`          | lib  | 1     | ⬜ `todo!()` |
| 3     | `partial_sums`         | lib  | 2     | ✅ passing |
| 4     | `insertion_sort`       | lib  | 3     | ✅ passing |
| 4     | `rpn`                  | bin  | 4     | ✅ passing |

Exercises marked `⬜` are the ones still to solve — `cargo test` fails until you implement
them, which is the point. Everything else is green.

## Notes

- Every exercise folder also contains a **`solution.rs`** — a complete, minimal reference
  solution that passes that exercise's tests. It is *not* compiled by `cargo test`; copy it
  into `src/lib.rs` (or `src/main.rs` for the binary exercises) when you want to use it.
- The test files are the official reboot01 / 01-edu `<slug>_test` suites — the same
  code the site compiles server-side, so passing locally means passing there.
- The original suites are separate `<slug>_test` crates; here they are wired up as
  Cargo integration tests (`tests/`), which is the idiomatic local equivalent. The
  assertions are unchanged.
- `rpn` is a binary: its tests run the compiled binary through
  `env!("CARGO_BIN_EXE_rpn")` instead of `cargo run --manifest-path ...`.
- `partial_sums`: the partitions are dropped from the **end** of the array, so
  `parts_sums(&[5, 18, 3, 23]) == [49, 26, 23, 5, 0]`.

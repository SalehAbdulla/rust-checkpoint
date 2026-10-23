# Checkpoint 2 — local practice

Local mirror of the **Checkpoint 2** exercises from <https://rust-checkpoints.appsyss.com>, with the same test cases the
checkpoints run.

An exercise that appears in more than one checkpoint is **copied into each of them**, so
every checkpoint folder below is self-contained: it holds *all* of that checkpoint's
exercises. The copies are identical and independent — editing one does not change the
others.

| Level | Exercise | Local path | Status |
| ----- | -------- | ---------- | ------ |
| 1 | `nextprime` | `checkpoint2/level1/nextprime` | ⚠️ does not compile yet |
| 1 | `previousprime` | `checkpoint2/level1/previousprime` | ⬜ `todo!()` |
| 1 | `reverse_it` | `checkpoint2/level1/reverse_it` | ✅ passing |
| 2 | `count_factorial_steps` | `checkpoint2/level2/count_factorial_steps` | ⬜ `todo!()` |
| 2 | `lucas_number` | `checkpoint2/level2/lucas_number` | ⬜ `todo!()` |
| 2 | `matrix_determinant` | `checkpoint2/level2/matrix_determinant` | ⬜ `todo!()` |
| 2 | `own_and_return` | `checkpoint2/level2/own_and_return` | ⚠️ starter incomplete |
| 3 | `check_user_name` | `checkpoint2/level3/check_user_name` | ⚠️ starter incomplete |
| 3 | `dress_code` | `checkpoint2/level3/dress_code` | ⚠️ starter incomplete |
| 3 | `get_document_id` | `checkpoint2/level3/get_document_id` | ⬜ `todo!()` |
| 4 | `order_books` | `checkpoint2/level4/order_books` | ⚠️ starter incomplete |
| 4 | `prime_checker` | `checkpoint2/level4/prime_checker` | ⚠️ starter incomplete |
| 4 | `rot21` | `checkpoint2/level4/rot21` | ⬜ `todo!()` |
| 5 | `queens` | `checkpoint2/level5/queens` * | ⬜ `todo!()` |
| 5 | `scytale_decoder` | `checkpoint2/level5/scytale_decoder` | ⬜ `todo!()` |

**Status** — ✅ passing · ⬜ `todo!()` (fails until implemented) · ⚠️ starter incomplete
(the skeleton won't compile until you fill in the blanks) · ⚠️ does not compile yet.

Adapted suites:
- `queens` — the site uses `usize` + `can_attack(self, other: Self)`.


## Running the tests

```console
$ cd <local path>
$ cargo test
```

## Notes

- The test files are the official reboot01 / 01-edu `<slug>_test` suites, wired up as Cargo
  integration tests (`tests/<slug>_test.rs`). The assertions are the ones the checkpoints use.
- Several exercises start from an **incomplete skeleton** — exactly what the site hands you.
  `cargo test` will not compile until you fill in the missing types, fields, variants or
  signatures. That is the exercise; the compiler errors tell you what is missing.
- `*` marks an exercise where the site's own test differs from the public 01-edu suite
  (it changed the signatures), so the local test file is adapted to the signatures this site
  uses. Confirmed against the site's runner, which reports the same test names.
- Every exercise folder also contains a **`solution.rs`** — a complete, minimal reference
  solution that passes that exercise's tests. It is *not* compiled by `cargo test`; copy it
  into `src/lib.rs` (or `src/main.rs` for the binary exercises) when you want to use it.

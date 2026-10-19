# Checkpoint 2 — local practice

Local mirror of the **Checkpoint 2** exercises from <https://rust-checkpoints.appsyss.com>, with the same test cases the
checkpoints run.

An exercise that also appears in an earlier checkpoint lives in that
checkpoint's folder — the table points to it.

| Level | Exercise | Local path | Status |
| ----- | -------- | ---------- | ------ |
| 1 | `nextprime` | `checkpoint2/level1/nextprime` | 1 test(s) waiting on `todo!()` |
| 1 | `previousprime` | `checkpoint2/level1/previousprime` | 1 test(s) waiting on `todo!()` |
| 1 | `reverse_it` | `checkpoint1/level2/reverse_it` | 1 passing |
| 2 | `count_factorial_steps` | `checkpoint2/level2/count_factorial_steps` | 2 test(s) waiting on `todo!()` |
| 2 | `lucas_number` | `checkpoint2/level2/lucas_number` | 1 test(s) waiting on `todo!()` |
| 2 | `matrix_determinant` | `checkpoint2/level2/matrix_determinant` | 3 test(s) waiting on `todo!()` |
| 2 | `own_and_return` | `checkpoint2/level2/own_and_return` | starter incomplete — fill in the blanks |
| 3 | `check_user_name` | `checkpoint2/level3/check_user_name` | starter incomplete — fill in the blanks |
| 3 | `dress_code` | `checkpoint2/level3/dress_code` | starter incomplete — fill in the blanks |
| 3 | `get_document_id` | `checkpoint2/level3/get_document_id` | 4 test(s) waiting on `todo!()` |
| 4 | `order_books` | `checkpoint2/level4/order_books` | starter incomplete — fill in the blanks |
| 4 | `prime_checker` | `checkpoint2/level4/prime_checker` | starter incomplete — fill in the blanks |
| 4 | `rot21` | `checkpoint2/level4/rot21` | 1 test(s) waiting on `todo!()` |
| 5 | `queens` | `checkpoint2/level5/queens` * | 6 test(s) waiting on `todo!()` |
| 5 | `scytale_decoder` | `checkpoint2/level5/scytale_decoder` | 5 test(s) waiting on `todo!()` |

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

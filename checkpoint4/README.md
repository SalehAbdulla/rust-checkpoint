# Final checkpoint — local practice

Local mirror of the **Final checkpoint** exercises from <https://rust-checkpoints.appsyss.com>, with the same test cases the
checkpoints run.

An exercise that also appears in an earlier checkpoint lives in that
checkpoint's folder — the table points to it.

| Level | Exercise | Local path | Status |
| ----- | -------- | ---------- | ------ |
| 1 | `count_factorial_steps` | `checkpoint2/level2/count_factorial_steps` | 2 test(s) waiting on `todo!()` |
| 1 | `matrix_multiplication` | `checkpoint1/level1/matrix_multiplication` | 3 passing |
| 1 | `min_and_max` | `checkpoint1/level1/min_and_max` | 1 passing |
| 2 | `counting_words` | `checkpoint1/level3/counting_words` | 6 test(s) waiting on `todo!()` |
| 2 | `modify_letter` | `checkpoint1/level2/modify_letter` | 4 passing |
| 2 | `reverse_it` | `checkpoint1/level2/reverse_it` | 1 passing |
| 2 | `smallest` | `checkpoint1/level2/smallest` | 4 passing |
| 3 | `inv_pyramid` | `checkpoint1/level3/inv_pyramid` | 1 test(s) waiting on `todo!()` |
| 3 | `nextprime` | `checkpoint2/level1/nextprime` | 1 test(s) waiting on `todo!()` |
| 3 | `partial_sums` | `checkpoint1/level3/partial_sums` | 2 test(s) waiting on `todo!()` |
| 3 | `previousprime` | `checkpoint2/level1/previousprime` | 1 test(s) waiting on `todo!()` |
| 3 | `prime_checker` | `checkpoint2/level4/prime_checker` | starter incomplete — fill in the blanks |
| 3 | `profanity_filter` | `checkpoint4/level3/profanity_filter` | 2 test(s) waiting on `todo!()` |
| 3 | `scytale_decoder` | `checkpoint2/level5/scytale_decoder` | 5 test(s) waiting on `todo!()` |
| 4 | `insertion_sort` | `checkpoint1/level4/insertion_sort` | 3 test(s) waiting on `todo!()` |
| 4 | `matrix_determinant` | `checkpoint2/level2/matrix_determinant` | 3 test(s) waiting on `todo!()` |
| 4 | `order_books` | `checkpoint2/level4/order_books` | starter incomplete — fill in the blanks |
| 4 | `rot21` | `checkpoint2/level4/rot21` | 1 test(s) waiting on `todo!()` |
| 4 | `rpn` | `checkpoint1/level4/rpn` | 4 test(s) waiting on `todo!()` |
| 5 | `blood_types_s` | `checkpoint3/level5/blood_types_s` * | 11 test(s) waiting on `todo!()` |
| 5 | `office_worker` | `checkpoint3/level4/office_worker` | starter incomplete — fill in the blanks |
| 6 | `lunch_queue` | `checkpoint3/level6/lunch_queue` * | starter incomplete — fill in the blanks |
| 6 | `matrix_display` | `checkpoint3/level4/matrix_display` | 5 test(s) waiting on `todo!()` |
| 6 | `queens` | `checkpoint2/level5/queens` * | 6 test(s) waiting on `todo!()` |
| 7 | `display_table` | `checkpoint4/level7/display_table` | starter incomplete — fill in the blanks |
| 7 | `drop_the_blog` | `checkpoint3/level6/drop_the_blog` | starter incomplete — fill in the blanks |
| 7 | `filter_table` | `checkpoint4/level7/filter_table` | starter incomplete — fill in the blanks |
| 8 | `flat_tree` | `checkpoint4/level8/flat_tree` | starter incomplete — fill in the blanks |
| 9 | `brackets_matching` | `checkpoint4/level9/brackets_matching` | 2 test(s) waiting on `todo!()` |
| 9 | `brain_fuck` | `checkpoint4/level9/brain_fuck` | 4 test(s) waiting on `todo!()` |

Adapted suites:
- `blood_types_s` — the site uses a by-value `can_receive_from` and no `Ord`.
- `lunch_queue` — the site's `Queue::search` returns `Option<(&String, &i32)>`.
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

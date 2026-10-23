# Final checkpoint — local practice

Local mirror of the **Final checkpoint** exercises from <https://rust-checkpoints.appsyss.com>, with the same test cases the
checkpoints run.

An exercise that appears in more than one checkpoint is **copied into each of them**, so
every checkpoint folder below is self-contained: it holds *all* of that checkpoint's
exercises. The copies are identical and independent — editing one does not change the
others.

| Level | Exercise | Local path | Status |
| ----- | -------- | ---------- | ------ |
| 1 | `count_factorial_steps` | `checkpoint4/level1/count_factorial_steps` | ⬜ `todo!()` |
| 1 | `matrix_multiplication` | `checkpoint4/level1/matrix_multiplication` | ✅ passing |
| 1 | `min_and_max` | `checkpoint4/level1/min_and_max` | ✅ passing |
| 2 | `counting_words` | `checkpoint4/level2/counting_words` | ✅ passing |
| 2 | `modify_letter` | `checkpoint4/level2/modify_letter` | ✅ passing |
| 2 | `reverse_it` | `checkpoint4/level2/reverse_it` | ✅ passing |
| 2 | `smallest` | `checkpoint4/level2/smallest` | ✅ passing |
| 3 | `inv_pyramid` | `checkpoint4/level3/inv_pyramid` | ⬜ `todo!()` |
| 3 | `nextprime` | `checkpoint4/level3/nextprime` | ⚠️ does not compile yet |
| 3 | `partial_sums` | `checkpoint4/level3/partial_sums` | ✅ passing |
| 3 | `previousprime` | `checkpoint4/level3/previousprime` | ⬜ `todo!()` |
| 3 | `prime_checker` | `checkpoint4/level3/prime_checker` | ⚠️ starter incomplete |
| 3 | `profanity_filter` | `checkpoint4/level3/profanity_filter` | ⬜ `todo!()` |
| 3 | `scytale_decoder` | `checkpoint4/level3/scytale_decoder` | ⬜ `todo!()` |
| 4 | `insertion_sort` | `checkpoint4/level4/insertion_sort` | ✅ passing |
| 4 | `matrix_determinant` | `checkpoint4/level4/matrix_determinant` | ⬜ `todo!()` |
| 4 | `order_books` | `checkpoint4/level4/order_books` | ⚠️ starter incomplete |
| 4 | `rot21` | `checkpoint4/level4/rot21` | ⬜ `todo!()` |
| 4 | `rpn` | `checkpoint4/level4/rpn` | ✅ passing |
| 5 | `blood_types_s` | `checkpoint4/level5/blood_types_s` * | ⬜ `todo!()` |
| 5 | `office_worker` | `checkpoint4/level5/office_worker` | ⚠️ starter incomplete |
| 6 | `lunch_queue` | `checkpoint4/level6/lunch_queue` * | ⚠️ starter incomplete |
| 6 | `matrix_display` | `checkpoint4/level6/matrix_display` | ⬜ `todo!()` |
| 6 | `queens` | `checkpoint4/level6/queens` * | ⬜ `todo!()` |
| 7 | `display_table` | `checkpoint4/level7/display_table` | ⚠️ starter incomplete |
| 7 | `drop_the_blog` | `checkpoint4/level7/drop_the_blog` | ⚠️ starter incomplete |
| 7 | `filter_table` | `checkpoint4/level7/filter_table` | ⚠️ starter incomplete |
| 8 | `flat_tree` | `checkpoint4/level8/flat_tree` | ⚠️ starter incomplete |
| 9 | `brackets_matching` | `checkpoint4/level9/brackets_matching` | ⬜ `todo!()` |
| 9 | `brain_fuck` | `checkpoint4/level9/brain_fuck` | ⬜ `todo!()` |

**Status** — ✅ passing · ⬜ `todo!()` (fails until implemented) · ⚠️ starter incomplete
(the skeleton won't compile until you fill in the blanks) · ⚠️ does not compile yet.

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

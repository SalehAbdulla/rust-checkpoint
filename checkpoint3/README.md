# Checkpoint 3 — local practice

Local mirror of the **Checkpoint 3** exercises from <https://rust-checkpoints.appsyss.com>, with the same test cases the
checkpoints run.

An exercise that also appears in an earlier checkpoint lives in that
checkpoint's folder — the table points to it.

| Level | Exercise | Local path | Status |
| ----- | -------- | ---------- | ------ |
| 1 | `counting_words` | `checkpoint1/level3/counting_words` | 6 test(s) waiting on `todo!()` |
| 1 | `inv_pyramid` | `checkpoint1/level3/inv_pyramid` | 1 test(s) waiting on `todo!()` |
| 1 | `nextprime` | `checkpoint2/level1/nextprime` | 1 test(s) waiting on `todo!()` |
| 1 | `partial_sums` | `checkpoint1/level3/partial_sums` | 2 test(s) waiting on `todo!()` |
| 1 | `previousprime` | `checkpoint2/level1/previousprime` | 1 test(s) waiting on `todo!()` |
| 1 | `reverse_it` | `checkpoint1/level2/reverse_it` | 1 passing |
| 2 | `check_user_name` | `checkpoint2/level3/check_user_name` | starter incomplete — fill in the blanks |
| 2 | `dress_code` | `checkpoint2/level3/dress_code` | starter incomplete — fill in the blanks |
| 2 | `get_document_id` | `checkpoint2/level3/get_document_id` | 4 test(s) waiting on `todo!()` |
| 3 | `negative_spelling` | `checkpoint3/level3/negative_spelling` | 4 test(s) waiting on `todo!()` |
| 3 | `queens` | `checkpoint2/level5/queens` * | 6 test(s) waiting on `todo!()` |
| 3 | `rpn` | `checkpoint1/level4/rpn` | 4 test(s) waiting on `todo!()` |
| 3 | `scytale_decoder` | `checkpoint2/level5/scytale_decoder` | 5 test(s) waiting on `todo!()` |
| 4 | `matrix_display` | `checkpoint3/level4/matrix_display` | 5 test(s) waiting on `todo!()` |
| 4 | `office_worker` | `checkpoint3/level4/office_worker` | starter incomplete — fill in the blanks |
| 4 | `organize_garage` | `checkpoint3/level4/organize_garage` | 2 test(s) waiting on `todo!()` |
| 5 | `blood_types_s` | `checkpoint3/level5/blood_types_s` * | 11 test(s) waiting on `todo!()` |
| 5 | `format_me` | `checkpoint3/level5/format_me` * | starter incomplete — fill in the blanks |
| 5 | `moving_targets` | `checkpoint3/level5/moving_targets` | starter incomplete — fill in the blanks |
| 6 | `car_rental` | `checkpoint3/level6/car_rental` | 4 test(s) waiting on `todo!()` |
| 6 | `drop_the_blog` | `checkpoint3/level6/drop_the_blog` | starter incomplete — fill in the blanks |
| 6 | `lunch_queue` | `checkpoint3/level6/lunch_queue` * | starter incomplete — fill in the blanks |

Adapted suites:
- `blood_types_s` — the site uses a by-value `can_receive_from` and no `Ord`.
- `format_me` — the site's `Park` text fields are `Option<String>`.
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

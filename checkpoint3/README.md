# Checkpoint 3 — local practice

Local mirror of the **Checkpoint 3** exercises from <https://rust-checkpoints.appsyss.com>, with the same test cases the
checkpoints run.

An exercise that appears in more than one checkpoint is **copied into each of them**, so
every checkpoint folder below is self-contained: it holds *all* of that checkpoint's
exercises. The copies are identical and independent — editing one does not change the
others.

| Level | Exercise | Local path | Status |
| ----- | -------- | ---------- | ------ |
| 1 | `counting_words` | `checkpoint3/level1/counting_words` | ✅ passing |
| 1 | `inv_pyramid` | `checkpoint3/level1/inv_pyramid` | ⬜ `todo!()` |
| 1 | `nextprime` | `checkpoint3/level1/nextprime` | ⚠️ does not compile yet |
| 1 | `partial_sums` | `checkpoint3/level1/partial_sums` | ✅ passing |
| 1 | `previousprime` | `checkpoint3/level1/previousprime` | ⬜ `todo!()` |
| 1 | `reverse_it` | `checkpoint3/level1/reverse_it` | ✅ passing |
| 2 | `check_user_name` | `checkpoint3/level2/check_user_name` | ⚠️ starter incomplete |
| 2 | `dress_code` | `checkpoint3/level2/dress_code` | ⚠️ starter incomplete |
| 2 | `get_document_id` | `checkpoint3/level2/get_document_id` | ⬜ `todo!()` |
| 3 | `negative_spelling` | `checkpoint3/level3/negative_spelling` | ⬜ `todo!()` |
| 3 | `queens` | `checkpoint3/level3/queens` * | ⬜ `todo!()` |
| 3 | `rpn` | `checkpoint3/level3/rpn` | ✅ passing |
| 3 | `scytale_decoder` | `checkpoint3/level3/scytale_decoder` | ⬜ `todo!()` |
| 4 | `matrix_display` | `checkpoint3/level4/matrix_display` | ⬜ `todo!()` |
| 4 | `office_worker` | `checkpoint3/level4/office_worker` | ⚠️ starter incomplete |
| 4 | `organize_garage` | `checkpoint3/level4/organize_garage` | ⬜ `todo!()` |
| 5 | `blood_types_s` | `checkpoint3/level5/blood_types_s` * | ⬜ `todo!()` |
| 5 | `format_me` | `checkpoint3/level5/format_me` * | ⚠️ starter incomplete |
| 5 | `moving_targets` | `checkpoint3/level5/moving_targets` | ⚠️ starter incomplete |
| 6 | `car_rental` | `checkpoint3/level6/car_rental` | ⬜ `todo!()` |
| 6 | `drop_the_blog` | `checkpoint3/level6/drop_the_blog` | ⚠️ starter incomplete |
| 6 | `lunch_queue` | `checkpoint3/level6/lunch_queue` * | ⚠️ starter incomplete |

**Status** — ✅ passing · ⬜ `todo!()` (fails until implemented) · ⚠️ starter incomplete
(the skeleton won't compile until you fill in the blanks) · ⚠️ does not compile yet.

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

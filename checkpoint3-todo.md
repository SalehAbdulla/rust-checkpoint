# Checkpoint 3 — Study TODO (non-duplicate questions)

The **10** exercises in `checkpoint3/` that are *not* copies of anything in `checkpoint1/` or
`checkpoint2/`. These are the only ones you have to actually learn — the other 12 exercises in
checkpoint 3 you already solved in an earlier checkpoint.

**Method — solve each question three times, one box per pass:**

| Pass | What it means |
| ---- | ------------- |
| 1 | Solve from scratch — let the compiler and `cargo test` guide you |
| 2 | Re-solve without looking at your pass-1 code |
| 3 | Re-solve from memory, timed — no `solution.rs`, no notes, no hints |

`cargo test` must be green in that exercise folder at the end of every pass.

## Progress

- [ ] **0 / 30** passes ticked
- [ ] **0 / 10** questions fully done (all 3 passes)

---

## Level 3

### 1. `negative_spelling` · 4 tests

`checkpoint3/level3/negative_spelling`

- [ ] Pass 1 — solve from scratch
- [ ] Pass 2 — re-solve, no reference
- [ ] Pass 3 — from memory, timed

## Level 4

### 2. `matrix_display` · 5 tests

`checkpoint3/level4/matrix_display`

- [ ] Pass 1 — solve from scratch
- [ ] Pass 2 — re-solve, no reference
- [ ] Pass 3 — from memory, timed

### 3. `office_worker` · 2 tests

`checkpoint3/level4/office_worker`

- [ ] Pass 1 — solve from scratch
- [ ] Pass 2 — re-solve, no reference
- [ ] Pass 3 — from memory, timed

### 4. `organize_garage` · 2 tests

`checkpoint3/level4/organize_garage`

- [ ] Pass 1 — solve from scratch
- [ ] Pass 2 — re-solve, no reference
- [ ] Pass 3 — from memory, timed


## Level 5

### 5. `blood_types_s` · 13 tests `*`

`checkpoint3/level5/blood_types_s`

- [ ] Pass 1 — solve from scratch
- [ ] Pass 2 — re-solve, no reference
- [ ] Pass 3 — from memory, timed

### 6. `format_me` · 3 tests `*`

`checkpoint3/level5/format_me`

- [ ] Pass 1 — solve from scratch
- [ ] Pass 2 — re-solve, no reference
- [ ] Pass 3 — from memory, timed

### 7. `moving_targets` · 3 tests

`checkpoint3/level5/moving_targets`

- [ ] Pass 1 — solve from scratch
- [ ] Pass 2 — re-solve, no reference
- [ ] Pass 3 — from memory, timed

## Level 6

### 8. `car_rental` · 6 tests

`checkpoint3/level6/car_rental`

- [ ] Pass 1 — solve from scratch
- [ ] Pass 2 — re-solve, no reference
- [ ] Pass 3 — from memory, timed

### 9. `drop_the_blog` · 3 tests

`checkpoint3/level6/drop_the_blog`

- [ ] Pass 1 — solve from scratch
- [ ] Pass 2 — re-solve, no reference
- [ ] Pass 3 — from memory, timed

### 10. `lunch_queue` · 6 tests `*`

`checkpoint3/level6/lunch_queue`

- [ ] Pass 1 — solve from scratch
- [ ] Pass 2 — re-solve, no reference
- [ ] Pass 3 — from memory, timed

---

`*` = the site changed the signatures vs. the public 01-edu suite, so the local test file is
adapted. Read `tests/<slug>_test.rs` carefully on pass 1 — the expected signature is the point.

Also useful: 5 of these 10 (`blood_types_s`, `drop_the_blog`, `lunch_queue`, `matrix_display`,
`office_worker`) reappear in `checkpoint4/`, so this work covers the final checkpoint too.

---

## Appendix — the other 8 non-green exercises in checkpoint 3

Not study material: these are duplicates of exercises you already have passing in `checkpoint2`.
One tick each, when `cargo test` is green in the **checkpoint-3 copy**.

**Copy your working code over from `checkpoint2/` (7)**

- [ ] `nextprime` — `checkpoint3/level1/nextprime` (from `checkpoint2/level1/nextprime`)
- [ ] `previousprime` — `checkpoint3/level1/previousprime` (from `checkpoint2/level1/previousprime`)
- [ ] `check_user_name` — `checkpoint3/level2/check_user_name` (from `checkpoint2/level3/check_user_name`)
- [ ] `dress_code` — `checkpoint3/level2/dress_code` (from `checkpoint2/level3/dress_code`)
- [ ] `get_document_id` — `checkpoint3/level2/get_document_id` (from `checkpoint2/level3/get_document_id`)
- [ ] `queens` — `checkpoint3/level3/queens` (from `checkpoint2/level5/queens`)
- [ ] `scytale_decoder` — `checkpoint3/level3/scytale_decoder` (from `checkpoint2/level5/scytale_decoder`)

**Fix — never actually passed (1)**

- [ ] `inv_pyramid` — `checkpoint3/level1/inv_pyramid`
      Your version is `(1..=i).chain((1..=i).rev())`, which prints the peak row twice.
      The reference is `(1..i).rev()` for the second half. Also broken in `checkpoint1/level3/inv_pyramid`.

**Already green in checkpoint 3 — nothing to do (4)**

- [x] `counting_words` · `partial_sums` · `reverse_it` · `rpn`


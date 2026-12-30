# Notes for working on this project

Purpose and table layout: [README.md](README.md). Calculation:
[docs/calculation.md](docs/calculation.md), export and images:
[docs/results.md](docs/results.md). Building, commit
format and releases: [CONTRIBUTING.md](CONTRIBUTING.md). Open items are GitHub
issues, created after the forms in `.github/ISSUE_TEMPLATE/`.

## Collaboration

- Talk to the maintainer in German; short, concrete, honest. Say clearly what
  is not checked or not finished.
- Commits and pushes only when asked. No `Co-Authored-By` lines in commits or
  pull requests.
- Never push to the default branch directly; work on a branch and open a pull
  request.
- Repository is public: no personal data, no measurements from experiments.

## Language

- Documentation, code, comments, issues and commit messages in English.
- Display texts are bilingual and live only in `locales/app.yml`; in code
  `tr!("module.key", name = value)`. Create them only when displaying. A test
  checks languages, placeholders, missing and unused keys. Tests run in German.

## Structure

Library (`src/lib.rs`) and program (`src/main.rs` only starts). Dependencies
point inwards: `app` > `workbook` > `evaluation`.

| Module | Purpose |
|---|---|
| `evaluation/` | Domain logic without files or interface: `rows` (range of an application), `roi` (baseline, peak, amplitude), `area` (area of a peak, like OriginPro), `noise` (spread without a response), `reference` (what applications are compared with), `measurement` (all ROIs and times of a table), `correction` (peaks corrected by hand), `report` (all ROIs and applications), `statistics` (mean, SD, SEM), `labels` (animal, slice, group and more), `exclusion` (reasons for left out ROIs), `trace` (mean signal, normalized) |
| `workbook/` | Exported files and Excel: `read` (measurement table), `biff2` (Excel 2 files, which calamine cannot read), `write` (results as new file), `append` (results added to a file), `csv` (long format for statistics), `files` (saves both together), `layout` (cells of both), `summary` (statistics over cells, slices and animals) |
| `figure/` | Image of the mean signal or one ROI: `svg` draws it, `scale_bar` finds its place, PNG is rendered from the same drawing |
| `present` | Display texts for results and errors |
| `presets` | Own texts to choose from, for each field; stored with the settings |
| `overview` | All saved evaluations compared by group, sex or type, with cells, slices or animals as n |
| `update` | Newest released version, asked only on request |
| `settings`, `saved`, `i18n` | Stored settings and evaluations (both versioned), languages and `tr!` |
| `app/` | Interface after Atomic Design: `theme` (tokens, light and dark), `atoms`, `molecules`, `organisms`, `pages`; `preview` (image before saving), `history` (undo and redo), `dot_plot` (values of groups side by side), `chart` (signal over time), `state`, `worker` (background thread), `update_check`, `example` (generated data), `screenshot`. egui only here |
| `testutil` | Generated tables and values for tests |

Errors are enums with `thiserror`, technical and English; `present` translates
them. Numbers of ROIs and applications are own types (`RoiNumber`,
`ApplicationNumber`), counted from 1.

## Tests

New logic gets tests in `src/tests/<module>.rs`, files only in temporary
folders. Before every commit `mise run check`; `mise run coverage` requires
90 % without `src/app/` and `main.rs`.

## Pitfalls

- Start and end are row numbers as Excel shows them, without any offset. This
  differs on purpose from v0.1.0.
- Saved evaluations are found by `Measurement::fingerprint`: changing it loses
  the stored inputs of all users.
- Users leave ROIs out on purpose. The others keep their number, and the export
  names the excluded ones. Only the CSV contains their results, marked.
- Users read the CSV with scripts and add to Excel files of earlier versions: do
  not change columns or move cells.
- A cell without a number stays as `None`. Never drop it: all following values
  would move to a wrong frame.
- `Range::rows` of calamine starts at the first used cell; use absolute
  positions.
- The release .exe has no console window: never start it from a script without
  a time limit.
- mise runs tasks with `cmd /c` on Windows: one command per `run` entry, double
  quotes only.

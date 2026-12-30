# Results and graphs

[← Back to the README](../README.md)

*Export* saves two files with matching names:

| File | For |
|---|---|
| `name.xlsx` | Reading: [Excel file](#excel-file) with results and summary |
| `name_long.csv` | Statistics, e.g. in R: [long format](#csv-file), one row per cell and application |

Both are saved, or none of them.

## Excel file

| Sheet | Content |
|---|---|
| `Results` | One row per ROI, and for each application `Base`, `Peak`, `norm Amp` and `AUC` side by side. Amplitudes are Excel formulas, peaks corrected by hand are coloured |
| `Applications` | For each measurement: animal, slice, sex, group, experiment type, app version, rows used, treatments, means, limits for no response, reference of the comparison, peaks corrected by hand, left out ROIs with reasons |
| `Summary` | Statistics for each application, see below |
| `Timing` | In the same rows as `Results`: seconds until the peak and how long it lasts. Empty without a response |
| `Compared` | In the same rows, from the second application on: `norm Amp` in % of the first application, whatever reference is chosen |
| `Noise` | In the same rows: noise, and the rise needed for a [response](calculation.md#no-response), both in % of the base |
| `Reference` | In the same rows: `norm Amp` in % of the [chosen reference](calculation.md#applications-compared); `Applications` names it |

ROIs that were left out are missing in the results; the others keep their number.
The values are explained in [Calculation](calculation.md).

## CSV file

It has the same measurements as the Excel file and all ROIs, also those left out:
**filter by `excluded` before calculating means.** Everything in the Excel
file leaves them out.

| Column | Content |
|---|---|
| `measurement` | Name of the measurement table |
| `animal`, `slice`, `sex`, `group`, `experiment_type` | As entered |
| `application`, `application_order` | Name and number of the application |
| `treatment` | As entered for the application |
| `start_row`, `end_row` | Rows of the application, as Excel shows them |
| `roi` | Number of the ROI |
| `f0`, `peak`, `peak_row` | Base, peak and its row |
| `amplitude_percent`, `auc_percent_s` | `norm Amp` and `AUC` |
| `response` | `FALSE` if there is no response, so the amplitude is 0 |
| `corrected_by_hand` | `TRUE` if the peak was chosen by hand |
| `response_limit_percent` | Limit for no response |
| `excluded`, `exclusion_reason` | Whether and why the ROI was left out |
| `time_to_peak_s`, `duration_s` | When the peak comes and how long it lasts; since version 0.6 |
| `percent_of_first` | `norm Amp` in % of the first application; since version 0.6 |
| `noise_percent`, `response_threshold_percent` | Noise, and the rise needed for a response, in % of the base; since version 0.8 |
| `noise_factor` | k of the rule for a response; since version 0.8 |
| `reference`, `reference_application` | Chosen reference, and which application it is for this ROI; since version 0.8 |
| `percent_of_reference` | `norm Amp` in % of the reference; since version 0.8 |

The file is UTF-8 with commas, decimal points and all digits. Missing values are
`NA`: statements left empty, the peak row and the times without a response, area
and times without a time column, and all results of a left out ROI that cannot be evaluated.

```r
data <- read.csv("name_long.csv")
included <- subset(data, !excluded)
```

An existing CSV file is only replaced or extended if it comes from this program
and belongs to the exported results.

## Statistics

The sheet `Summary` has mean, standard deviation (SD), standard error (SEM) and
the share of responding cells, with three kinds of n:

- **Cells:** every ROI counts.
- **Slices:** mean of the cells of a slice, then statistics over the slices.
- **Animals:** mean of the slices of an animal, then statistics over the animals.

A cell without a response always counts as 0. Measurements with the same animal
and slice belong together. Without this information every measurement counts as
its own slice, and the statistics over the animals stay empty.

## Several measurements in one file

*Add to results file* puts a further measurement below the others in an Excel
file exported before, and also below those in the CSV file beside it
(`name_long.csv`). Close both files in Excel before.

- Its applications must have the same names and order.
- A measurement that is already in the Excel file is refused. If you delete its
  rows there to add it again, its rows in the CSV file are replaced.
- If there is no CSV file beside the Excel file, e.g. because it was renamed, a
  new one starts with the added measurement; the earlier ones are missing in it.
- Your own notes and formats in the file stay.
- The summary is calculated again from all measurements in the file.
- Animal and slice can also be filled in later in the sheet `Applications`; the
  summary uses them with the next measurement added. CSV files do not change with
  the Excel file.

### Files of earlier versions

Versions 0.3 to 0.6 saved an own CSV file for each measurement added, e.g.
`name_measurement_long.csv`. These files stay, and their measurements are not
copied to `name_long.csv`. Read all of them together:

```r
files <- list.files(pattern = "^name_.*long\\.csv$")
data <- dplyr::bind_rows(lapply(files, read.csv))
```

CSV files up to version 0.7 have fewer columns. If a measurement is added, the
rows before get `NA` there.

Measurements can be added to files of version 0.2, too. What the file contains
about its earlier measurements is not changed:

- Each measurement keeps the version it was evaluated with. Versions up to 0.2.1
  did not write one, so an empty *App version* means one of them.
- Sex, group, experiment type, treatments and reasons are missing for them, and
  they have no CSV file. To get both, load the measurement again, evaluate it and
  export it under a new name.
- Files up to version 0.5 have no sheets `Timing` and `Compared`, those up to 0.7
  no `Noise` and `Reference`. They are added; the rows of the earlier measurements stay empty there.
- Only the sheet `Summary` is calculated again, as before.

Files without the column `AUC`, as before version 0.2, are refused and stay as
they are.

## Comparing all measurements

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-overview-dark.png">
  <img src="screenshot-overview.png" alt="Two groups compared for two applications, every cell as a dot">
</picture>

*Compare all measurements* on the start page shows the `norm Amp` of every
application by group, sex or type, without an Excel file. It can also show each
cell in % of its first response, also if another reference was chosen for a measurement.

- **n** can be cells, slices or animals, with the same rules as in the
  [statistics](#statistics). If an animal is missing, there is no result per
  animal for this group.
- Applications belong together if name and treatment are the same; upper and
  lower case do not matter.
- Untick measurements that should not take part, or choose *All* or *None*; this
  is remembered. The × takes a measurement out of the list for good; its file
  stays untouched.
- Only complete evaluations can be compared. Those of versions up to 0.5 have to
  be opened once.
- A note appears if the measurements were evaluated with different limits for
  *No response*. Those of versions up to 0.7 have to be opened once, so that
  noise counts in them, too.

The page describes the data. It does not test whether a difference is
significant; use the CSV files for that.

## Graph as image

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-export-dark.png">
  <img src="screenshot-export.png" alt="Page to save the results, with a preview of the graph">
</picture>

*Save results* shows the graph as it will be saved: the mean signal of the
evaluated ROIs with its standard error (SEM), or the chosen ROI as a single
example. It is written as PNG (300 dpi at 180 mm width) or SVG.

- **Signal:** ΔF/F₀ in percent. The image shows the whole recording as one
  continuous line, so it has a single F₀: the base of the first application.
- **Axes and scale bar** can be switched on and off separately.
- **Scale bar:** shows minutes and percent of the signal. It is before the first
  application, and the graph starts earlier if it needs more space there. Its
  time comes from the time column and is left out without one.

This is only about the image. In the results `norm Amp` and `AUC` use the base of
**each application**. If the signal drifts, later peaks in the image therefore
differ from `norm Amp`.

The peaks of the mean signal are also lower than the mean `norm Amp`: the graph
is the mean of all cells at one moment, and they do not reach their peak at the
same time.

# ROI Calculator

[![CI](https://github.com/Daedaleus/ROICalculator/actions/workflows/ci.yml/badge.svg)](https://github.com/Daedaleus/ROICalculator/actions/workflows/ci.yml)
[![Audit](https://github.com/Daedaleus/ROICalculator/actions/workflows/audit.yml/badge.svg)](https://github.com/Daedaleus/ROICalculator/actions/workflows/audit.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

Evaluates **regions of interest (ROIs)** from an Excel table of an experiment:
it shows the signal over time, calculates base, peak, amplitude and area under the curve of each ROI
for every application and exports the results as an Excel file.

The interface is available in **English and German** (follows the operating
system, changeable in the window).

![Signal over time and results of two applications](docs/screenshot.png)

## Usage

1. *Load file*: choose the Excel table (`.xls` or `.xlsx`, also the very old
   Excel 2 format).
2. Untick ROIs that should not be evaluated. They are missing in chart, mean
   and results; the others keep their number. *All* and *None* change every ROI
   at once.
3. Set the number of applications and enter name (optional), start and end row
   of each. Rows are counted as Excel shows them. The chart marks the rows used
   for base and peak; drag the edges of the peak area to move start and end.
   With
   *Place in chart* you press the mouse button at the start in the chart and
   drag to the end. *Highlight* one ROI to see its line, its peaks and
   their rows, for example to check that the right peak is used. If it is not,
   click the right one on the line or choose *No response*; *Automatic* undoes
   it.
4. *Evaluate* shows the mean amplitude per application.
5. *Export* saves all results.

Inputs, left out ROIs and corrections are kept for every measurement and come
back when it is loaded again, even if the file was moved or renamed.

### Input table

The sheet `Input` is read, or the first sheet if there is none with this name.

| Part | Content |
|---|---|
| Column A | Labels (not evaluated) |
| Column B | Time in seconds, for the area under the curve |
| Column C and following | One ROI per column |
| Row 1 | Headings (not evaluated) |
| Row 2 and following | One measured value per row |

### Calculation

| Value | Meaning |
|---|---|
| Base | Mean of the 40 rows before the start row |
| Peak | Highest value from start to end row, both included |
| norm Amp | 100 × (Peak − Base) / Base |
| AUC | Area under the curve of the peak: 100 × area / Base, in % · s. The area is the signal above its own baseline over time (trapezoidal rule) |
| Mean norm Amp, Mean AUC | Mean of all evaluated ROIs for one application |

The start must be at least row 42, so that there are 40 rows before it. A
missing value in the base is reported as an error; missing values in the peak
range are skipped. For a peak corrected by hand the amplitude uses the chosen
row; with *No response* the peak equals the base, amplitude and AUC are 0. The same
happens automatically if the mean of 3 neighbouring rows never rises above a
limit, 6 % of the base unless changed; 0 % turns this off.
Without times the AUC stays empty.

Divided by the base, like the amplitude, the AUC does not depend on how bright a
cell is. The area itself follows *Integrate Peaks* of the Peak Analyzer in
OriginPro with the raw signal; the program shows it below the chart for the
highlighted ROI, to compare both. The program finds the limits and the baseline itself:

- The peak ends on both sides where the mean of 3 rows is no longer above the
  noise. This may be outside of the start and end row.
- The baseline is a straight line between the medians of the 40 rows before and
  after the peak. The chart shows it dashed for the highlighted ROI.

Areas integrated by hand differ, most of all for weak or several peaks.

Version 0.1.0 and the Python predecessor
[RoiCalc](https://github.com/Daedaleus/RoiCalc) counted start and end from row 5
and searched the peak three rows later. With row numbers as input their base is
5 rows and their peak 8 rows too late.

### Exported file

The sheet `Results` has one row per ROI and for each application the columns
`Base`, `Peak`, `norm Amp` and `AUC` side by side. Amplitudes are Excel formulas. The
sheet `Applications` lists the rows used, the means, the limit for no response, the ROIs that were
left out and the peaks corrected by hand, which are also coloured in `Results`.

The sheet `Summary` has mean, standard deviation (SD), standard error (SEM) and
the share of responding cells for each application, with three kinds of n:

- **Cells:** every ROI counts.
- **Slices:** mean of the cells of a slice, then statistics over the slices.
- **Animals:** mean of the slices of an animal, then statistics over the animals.

A cell without a response always counts as 0. Measurements with the same animal
and slice belong together; without this information every measurement counts as
its own slice, and the statistics over the animals stay empty.

*Add to results file* puts a further measurement below the others in a file
exported before. Its applications must have the same names and order. Own notes
and formats in the file stay; a measurement that is already in it is refused.
The summary is calculated again from all measurements in the file. Animal and
slice can also be filled in later in the sheet `Applications`; the summary uses
them with the next measurement added.

### Graph as image

*Save graph as image* writes the mean signal of the evaluated ROIs with its
standard error (SEM), or the highlighted ROI as a single example, as PNG
(300 dpi at 180 mm width) or SVG. Axes and a scale bar can be switched on and
off separately. The scale bar shows minutes and percent of the signal; it is
before the first application, and the graph starts earlier if it needs more
space there. Its time comes from the time column of the
table and is left out without one.

The signal is ΔF/F₀ in percent; F₀ is the base of the **first** application for
the whole recording.

The peaks in the graph are lower than the mean `norm Amp`: the graph is the mean
of all cells at one moment, and they do not reach their peak at the same time.
In addition `norm Amp` always uses the base right before the application.

## Installation

Releases (once published) are on the
[releases page](https://github.com/Daedaleus/ROICalculator/releases) with
checksums and a signed build provenance attestation:

```
gh attestation verify <file> --repo Daedaleus/ROICalculator
```

To build it yourself, see [CONTRIBUTING.md](CONTRIBUTING.md). On Linux the file
dialogs need `zenity` or `kdialog`.

## Privacy

Everything stays on your computer; the program makes no network requests. It
only reads the chosen table, writes the export and stores language, window
position and the inputs of earlier evaluations (names, rows, left out ROIs and
corrections, but no measured values). The loaded table is never overwritten.

## Contributing

Bug reports and ideas are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md).
Please report security problems privately, see [SECURITY.md](SECURITY.md).

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

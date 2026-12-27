# ROI Calculator

[![CI](https://github.com/Daedaleus/ROICalculator/actions/workflows/ci.yml/badge.svg)](https://github.com/Daedaleus/ROICalculator/actions/workflows/ci.yml)
[![Audit](https://github.com/Daedaleus/ROICalculator/actions/workflows/audit.yml/badge.svg)](https://github.com/Daedaleus/ROICalculator/actions/workflows/audit.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

Evaluates **regions of interest (ROIs)** from an Excel table of an experiment:
for every application it calculates baseline, peak and amplitude of each ROI
and exports the results as an Excel file.

The interface is available in **English and German** (follows the operating
system, changeable in the window).

![Two applications evaluated for twelve ROIs](docs/screenshot.png)

## Usage

1. *Load file*: choose the Excel table (`.xls` or `.xlsx`, also the very old
   Excel 2 format).
2. Set the number of applications and enter start and end frame of each.
3. *Evaluate* shows the mean amplitude per application.
4. *Export* saves all results.

### Input table

The sheet `Input` is read, or the first sheet if there is none with this name.

| Part | Content |
|---|---|
| Column A | Labels (not evaluated) |
| Column B | Time (not evaluated) |
| Column C and following | One ROI per column |
| Rows 1–4 | Not evaluated |
| Row 5 and following | One frame per row, counted from 0 |

### Calculation

| Value | Meaning |
|---|---|
| Base | Mean of the 40 frames before the start frame |
| Peak | Highest value from start + 3 up to, but not including, end + 3 |
| Normalized Base | 100 |
| Normalized Peak | Peak / Base × 100 |
| Amplitude | Normalized Peak − Normalized Base |
| Mean Amplitude | Mean of the amplitudes of all ROIs for one application |

The calculation is the same as in the Python predecessor
[RoiCalc](https://github.com/Daedaleus/RoiCalc). A missing value in the
baseline is reported as an error; missing values in the peak range are skipped.

### Exported file

The sheet `Results` has one row per ROI and application, the sheet
`Applications` the mean amplitude per application.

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
only reads the chosen table, writes the export and stores language and window
position. The loaded table is never overwritten.

## Contributing

Bug reports and ideas are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md).
Please report security problems privately, see [SECURITY.md](SECURITY.md).

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

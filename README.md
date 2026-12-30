<div align="center">

<img src="assets/icon.png" alt="" width="96">

# ROI Calculator

**Evaluate calcium imaging recordings: from an Excel table to peaks, areas, statistics and graphs.**

[![Release](https://img.shields.io/github/v/release/Daedaleus/ROICalculator)](https://github.com/Daedaleus/ROICalculator/releases/latest)
[![CI](https://github.com/Daedaleus/ROICalculator/actions/workflows/ci.yml/badge.svg)](https://github.com/Daedaleus/ROICalculator/actions/workflows/ci.yml)
[![Audit](https://github.com/Daedaleus/ROICalculator/actions/workflows/audit.yml/badge.svg)](https://github.com/Daedaleus/ROICalculator/actions/workflows/audit.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

[Download](https://github.com/Daedaleus/ROICalculator/releases/latest) ·
[Quick start](#quick-start) ·
[Documentation](#documentation) ·
[Report a bug](https://github.com/Daedaleus/ROICalculator/issues)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-dark.png">
  <img src="docs/screenshot.png" alt="One ROI with its peaks and areas for two applications, beside a list of all ROIs">
</picture>

A desktop app for Windows and Linux. It reads the signal of your **regions of
interest (ROIs)** and calculates how strongly each of them responds to every
application of a substance.

## Features

- **Base, peak, amplitude and area under the curve** for each ROI and
  application, calculated by the same rules for all cells
- **Made for checking:** all ROIs in a list with a small curve and their result;
  every change is calculated at once
- **Interactive chart:** drag start and end of an application, click the right
  peak if the program took the wrong one
- **Noise is no response:** the limit follows the noise of each ROI and is shown
  in the chart
- **Statistics** over cells, slices and animals: mean, SD, SEM and share of
  responding cells
- **Applications compared:** each cell in % of its first, last or largest response, e.g. to see
  whether an antagonist works
- **All measurements at a glance:** groups, sexes or types compared, with every
  cell, slice or animal as a dot
- **Excel export**, with several measurements in one results file, and a **CSV
  file for statistics** in R
- **Graphs as PNG or SVG:** mean ± SEM or a single ROI, with axes or a scale bar,
  with a preview
- **Remembers your inputs** for every measurement, to continue later
- **Works offline**, in English and German, in light and dark

## Installation

Download the file for your system from the
[latest release](https://github.com/Daedaleus/ROICalculator/releases/latest) and
start it. Nothing has to be installed.

| System | File | Note |
|---|---|---|
| Windows (x64) | `roicalc-windows-x64.exe` | Not code-signed. If SmartScreen warns: *More info* > *Run anyway* |
| Linux (x64) | `roicalc-linux-x64` | Make it executable with `chmod +x`; the file dialogs need `zenity` or `kdialog` |

On Windows the program uses DirectX 12, and OpenGL only if that is not available.
The environment variable `WGPU_BACKEND` (`dx12` or `gl`, on Linux `vulkan` or
`gl`) chooses one.

<details>
<summary>Verify the download</summary>

Every release has checksums (`SHA256SUMS.txt`) and a signed build provenance
attestation. With the [GitHub CLI](https://cli.github.com):

```
gh attestation verify <file> --repo Daedaleus/ROICalculator
```

</details>

To build it yourself, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Quick start

1. **Open a measurement:** drop your [Excel table](#input-table) on the window or
   choose the file. Earlier measurements are listed to continue them; the ×
   takes one out of the list.
2. **Set the applications:** enter start and end row as Excel shows them, or use
   *In chart* and drag from start to end. Name and treatment are optional, like
   animal, slice, group, sex and type at the top. The arrow in a field remembers
   texts you need again, so that they are always spelled the same.
3. **Check the ROIs** one after the other, also with the arrow keys; the space
   bar leaves a ROI out and Ctrl+Z takes back any change. If the wrong peak is used, click the
   right one in the chart or choose *No response*. *Leave out* a ROI that should
   not be evaluated, and state why; own reasons can be remembered, too.
4. **Save results:** Excel and CSV files, or a graph as image.
5. **Compare all measurements** from the start page, e.g. two groups.

Language and colours follow your system; *Settings* changes them.

### Input table

An `.xls` or `.xlsx` file. The sheet `Input` is read, or the first sheet if there
is none with this name.

| | A | B | C | D | … |
|---|---|---|---|---|---|
| **Row 1** | *heading* | *heading* | *heading* | *heading* | |
| **Row 2** | *label* | time in s | ROI 1 | ROI 2 | … |
| **Row 3** | *label* | time in s | ROI 1 | ROI 2 | … |

Headings and labels are not evaluated. Without times everything works except the
area under the curve and the time axis.

## Documentation

| Page | Content |
|---|---|
| [Calculation](docs/calculation.md) | Formulas, rules for peaks, baseline and *No response* |
| [Results and graphs](docs/results.md) | Exported Excel and CSV files, statistics, adding measurements, comparing them, images |
| [Contributing](CONTRIBUTING.md) | Building, tests, commit format, releases |

## Privacy

Everything stays on your computer. The program only uses the internet when you
click *Search for a new version*, and then sends nothing about you. It
stores settings, remembered texts, window position and your earlier evaluations:
what you entered, the location of the file and the amplitude of each cell, but
not the measured signal. The loaded table is never overwritten.

## Contributing

Bug reports and ideas are welcome as
[issues](https://github.com/Daedaleus/ROICalculator/issues), see
[CONTRIBUTING.md](CONTRIBUTING.md). Please report security problems privately,
see [SECURITY.md](SECURITY.md).

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

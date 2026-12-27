# Results and graphs

[← Back to the README](../README.md)

## Exported file

| Sheet | Content |
|---|---|
| `Results` | One row per ROI, and for each application `Base`, `Peak`, `norm Amp` and `AUC` side by side. Amplitudes are Excel formulas, peaks corrected by hand are coloured |
| `Applications` | Rows used, means, limit for no response, left out ROIs and peaks corrected by hand |
| `Summary` | Statistics for each application, see below |

ROIs that were left out are missing in the results; the others keep their number.
The values are explained in [Calculation](calculation.md).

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

*Add to results file* puts a further measurement below the others in a file
exported before.

- Its applications must have the same names and order.
- A measurement that is already in the file is refused.
- Your own notes and formats in the file stay.
- The summary is calculated again from all measurements in the file.
- Animal and slice can also be filled in later in the sheet `Applications`; the
  summary uses them with the next measurement added.

## Graph as image

*Save graph as image* writes the mean signal of the evaluated ROIs with its
standard error (SEM), or the highlighted ROI as a single example, as PNG (300 dpi
at 180 mm width) or SVG.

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

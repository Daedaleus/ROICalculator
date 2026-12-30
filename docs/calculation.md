# Calculation

[← Back to the README](../README.md)

| Value | Meaning |
|---|---|
| Base (F₀) | Mean of the 40 rows before the start row, for each application on its own |
| Peak | Highest value from start to end row, both included |
| norm Amp | 100 × (Peak − Base) / Base, in % |
| AUC | 100 × area of the peak / Base, in % · s |
| Mean norm Amp, Mean AUC | Mean of all evaluated ROIs for one application |

## Rows

- Start and end are row numbers as Excel shows them. Version 0.1.0 counted
  differently; its results cannot be compared.
- The start must be at least row 42, so that there are 40 rows before it.
- A missing value in the base is reported as an error; missing values in the peak
  range are skipped.

## No response

A ROI responds if the highest mean of 3 neighbouring rows rises above the base
by at least both of these:

- **A fixed limit:** 5 % of the base unless changed (6 % up to version 0.3.0).
- **A multiple of its noise:** k × noise / √3, with k = 5.5 unless changed. The
  noise is 1.4826 × the median absolute deviation of the 40 rows before the
  start, for each ROI and application on its own. √3, because the mean of 3 rows
  has less noise than a single one.

0 turns either part off. Otherwise there is no response: the peak equals the
base; amplitude and AUC are 0. The chart shows the higher of both as a dashed
line for the highlighted ROI. It is compared with the mean of 3 rows, so a single
row may lie above it without a response.

The highest of many means lies well above the base by chance alone, therefore k
is higher than the usual 2 or 3. A higher k accepts less noise, but misses more
weak responses. Choose it before the analysis, use the same for all measurements
and state it with the results. A peak within the 40 rows before the start raises
base and noise; move the start in this case.

You can also choose *No response* or a peak yourself; the rule then does not
matter. Versions up to 0.7 only had the fixed limit. If one of their evaluations
is opened, the new rule applies, and a note says how many results it changed.

## Peaks corrected by hand

Choose the ROI in the list and click the right peak on its orange line. The
amplitude then uses this row. *Back to automatic* undoes it.

## Area under the curve

The area is the signal above its own baseline over time (trapezoidal rule). The
program finds the limits and the baseline itself:

- **Limits:** the peak ends on both sides where the mean of 3 rows is no longer
  above the noise. This may be outside of the start and end row. If the signal
  does not return to the baseline between two peaks, they count as one response.
- **Baseline:** a straight line between the medians of the 40 rows before and
  after the peak. The chart shows it dashed for the chosen ROI, with the area filled.

Divided by the base, like the amplitude, the AUC does not depend on how bright a
cell is. Without times in the table it stays empty.

### Comparison with OriginPro

The area follows *Integrate Peaks* of the Peak Analyzer in OriginPro with the raw
signal. To compare both, hold the mouse over the result of the chosen ROI: the
program shows this area, too. Areas integrated by hand differ, most of all for weak or several peaks.

## Timing

- **Time to peak:** seconds from the start row to the row of the peak.
- **Duration:** seconds between the limits of the area, see above: from the rise
  of the peak until the signal has returned. It stays empty if the peak hardly
  stands out from the noise, because its limits are then unknown.

ROIs without a response have no times. They are missing in the means, unlike for
`norm Amp` and AUC, where they count as 0. Without times in the table both stay
empty.

## Applications compared

For each cell on its own: 100 × `norm Amp` / `norm Amp` of its reference. 50 %
means that the cell reacts half as strongly. The reference is the first
application unless you choose the last one, any other or the largest response of
each cell. With the largest response, no value is above 100 %.

- A cell without a response to its reference has nothing to compare with. It
  stays empty and is missing in the means; the program shows how many these are.
- No response to another application counts as 0 %.
- Means are means of these percentages, not percentages of the means. Cells with
  a very weak reference can reach high values and weigh a lot.

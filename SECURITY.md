# Security policy

## Supported versions

Only the [latest release](https://github.com/Daedaleus/ROICalculator/releases/latest)
receives fixes.

## Reporting a vulnerability

Please **do not** open a public issue. Use GitHub's
[private vulnerability reporting](https://github.com/Daedaleus/ROICalculator/security/advisories/new)
instead. This is a hobby project, so please allow some time for a fix.

## What the program does on your computer

- Reads the Excel file you choose and writes exports and images where you
  choose. *Add to results file* changes the file you choose.
- Stores settings, remembered texts, window position and your earlier
  evaluations in its data directory (`%APPDATA%\roicalc` on Windows): names,
  treatments, rows, corrections, left out ROIs with reasons, animal, slice, sex,
  group, experiment type, the location of the file and the amplitude of each
  cell, but not the measured signal.
- Makes one network request when you click *Search for a new version*: it asks
  GitHub for the address of the latest release and downloads nothing. Links open
  in your browser.

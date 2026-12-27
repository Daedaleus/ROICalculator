## Download

| System | File |
|---|---|
| Windows (x64) | `roicalc-windows-x64.exe` |
| Linux (x64) | `roicalc-linux-x64` |

Every file was built by GitHub Actions from the tagged commit, scanned with
ClamAV (and Microsoft Defender for Windows) and has a signed build
provenance attestation.

## Verify your download

Checksum (PowerShell):

```powershell
Get-FileHash .\roicalc-windows-x64.exe -Algorithm SHA256
```

Compare the result with `SHA256SUMS.txt`.

Origin (needs the [GitHub CLI](https://cli.github.com)):

```
gh attestation verify roicalc-windows-x64.exe --repo Daedaleus/ROICalculator
```

The program is not code-signed, so Windows SmartScreen may warn on first
start ("More info" > "Run anyway").

# COCOMO II.2000 & COCOMO 81 Engineering Report — `siemens-c10`

- **Repository:** `https://github.com/Mr-Kumar-Abhishek/siemens-c10`
- **Live Site:** `https://mr-kumar-abhishek.github.io/siemens-c10/`
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Cost Rate:** `$11,257.20 / PM` (`152 hrs / PM`, USD only)
- **Measured Non-Blank Rust SLOC:** `3,103` (`3.1030 KSLOC`)
- **Firmware Footprint:** `29,672 / 524,288` bytes (`5.66%`)

## COCOMO II.2000 & COCOMO 81 Estimates (USD)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 3.103 | 7.88 | 1,197.9 | 5.48 | 1.44 | **$88,718** |
| Basic COCOMO 81 — Semi-Detached | 3.103 | 10.66 | 1,620.9 | 5.72 | 1.86 | **$120,046** |
| COCOMO II.2000 — Nominal | 3.103 | 10.21 | 1,552.4 | 7.68 | 1.33 | **$114,971** |
| COCOMO II.2000 — Classical Calibrated | 3.103 | 4.36 | 662.5 | 5.73 | 0.76 | **$49,063** |
| COCOMO II.2000 — AI-Tools Calibrated | 3.103 | 1.80 | 273.1 | 4.35 | 0.41 | **$20,224** |

## Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
- **AI-Tools Calibrated:** `ΣSF = 5.22`, `E_exp = 0.9622`, `F = 0.29044`, `EAF = 0.205543` (`TOOL = Very High`)

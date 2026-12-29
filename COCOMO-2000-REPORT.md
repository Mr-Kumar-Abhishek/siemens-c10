# COCOMO II.2000 Estimation Report — `siemens-c10`

- **Repository:** `Mr-Kumar-Abhishek/siemens-c10`
- **Model:** COCOMO II.2000 Post-Architecture (Embedded / `#![no_std]` Firmware + WASM Emulator)
- **Measured Non-Blank SLOC:** `3,320` (`3.3200 KSLOC`)

## Measured Module Breakdown

| Component | Non-Blank SLOC | KSLOC |
|---|---:|---:|
| `crates/c10-arch` | 365 | 0.3650 |
| `crates/c10-drivers` | 741 | 0.7410 |
| `crates/c10-kernel` | 548 | 0.5480 |
| `crates/c10-os` | 1,153 | 1.1530 |
| `crates/c10-sim` | 126 | 0.1260 |
| `crates/c10-wasm` | 96 | 0.0960 |
| `web/` (`index.html`, `style.css`, `app.js`) | 291 | 0.2910 |
| **Total** | **3,320** | **3.3200** |

## COCOMO II.2000 Parameters & Output

- **Scale Exponent ($E$):** $B + 0.01 \sum SF_j = 0.91 + 0.01 \times 18.97 = 1.0997$
- **Effort Multiplier ($\prod EM_i$):** `1.00` (nominal baseline)
- **Nominal Effort ($PM$):** $2.94 \times (3.3200)^{1.0997} \times 1.00 \approx 11.00\text{ Person-Months}$
- **Nominal Schedule ($TDEV$):** $3.67 \times (11.00)^{0.28 + 0.2 \times (1.0997 - 0.91)} \approx 8.01\text{ Months}$
- **Firmware Footprint:** `29,512 / 524,288` bytes (`5.63%` of 512 KB Siemens C10 internal flash)

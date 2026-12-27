# COCOMO II.2000 & COCOMO 81 Engineering Report — `sony-ericsson-t68i`

- **Repository:** https://github.com/Mr-Kumar-Abhishek/sony-ericsson-t68i
- **Live Site:** https://mr-kumar-abhishek.github.io/sony-ericsson-t68i/
- **Reference:** [Sony Ericsson T68i Specifications (GSMArena)](https://m.gsmarena.com/sony_ericsson_t68i-325.php)
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `Cargo.lock`, `docs/COCOMO-2000-REPORT.md`, `site/`

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Rust (`crates/*`) | 26 | 2,026 | 243 | 67 | **1,716** |
| Linker, Manifests, Makefile & CI | 10 | 307 | 37 | 0 | **270** |
| Markdown Docs (`README.md`) | 1 | 42 | 10 | 0 | **32** |
| Other Config (`.gitignore`, `LICENSE`) | 2 | 26 | 4 | 0 | **22** |
| **Code, Configs & Build Subtotal** | **36** | — | — | — | **1,986** |
| **All Tracked Text Total** | **39** | — | — | — | **2,040** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 1.986$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.986 | 4.93 | 749.8 | 4.58 | 1.08 | **$55,529** | **47,19,965** |
| Basic COCOMO 81 — Semi-Detached | 1.986 | 6.47 | 983.3 | 4.81 | 1.35 | **$72,826** | **61,90,238** |
| COCOMO II.2000 — Nominal | 1.986 | 6.25 | 950.3 | 6.57 | 0.95 | **$70,383** | **59,82,523** |
| COCOMO II.2000 — Classical Calibrated | 1.986 | 2.76 | 419.2 | 4.99 | 0.55 | **$31,045** | **26,38,828** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.986 | 1.17 | 177.7 | 3.84 | 0.30 | **$13,164** | **11,18,961** |

### B. All Tracked Text ($K = 2.040$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 2.040 | 5.07 | 771.2 | 4.63 | 1.09 | **$57,115** | **48,54,810** |
| Basic COCOMO 81 — Semi-Detached | 2.040 | 6.67 | 1,013.3 | 4.86 | 1.37 | **$75,048** | **63,79,055** |
| COCOMO II.2000 — Nominal | 2.040 | 6.44 | 978.8 | 6.63 | 0.97 | **$72,490** | **61,61,649** |
| COCOMO II.2000 — Classical Calibrated | 2.040 | 2.83 | 430.9 | 5.03 | 0.56 | **$31,911** | **27,12,441** |
| COCOMO II.2000 — AI-Tools Calibrated | 2.040 | 1.20 | 182.4 | 3.87 | 0.31 | **$13,508** | **11,48,221** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **1,986 SLOC** (`36` files) | **2,040 SLOC** (`39` files) |
| **COCOMO II.2000 — Nominal** | **6.25 PM** · 6.57 mo · **$70,383** (`59,82,523 INR`) | 6.44 PM · 6.63 mo · **$72,490** (`61,61,649 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **2.76 PM** · 4.99 mo · **$31,045** (`26,38,828 INR`) | 2.83 PM · 5.03 mo · **$31,911** (`27,12,441 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **1.17 PM** · 3.84 mo · **$13,164** (`11,18,961 INR`) | 1.20 PM · 3.87 mo · **$13,508** (`11,48,221 INR`) |

---

## 4. Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`, `Cost_INR = Cost_USD × 85`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
- **AI-Tools Calibrated:** `ΣSF = 5.22`, `E_exp = 0.9622`, `F = 0.29044`, `EAF = 0.205543` (`TOOL = Very High`)

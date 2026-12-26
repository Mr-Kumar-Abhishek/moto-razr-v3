# COCOMO II.2000 & COCOMO 81 Engineering Report — `moto-razr-v3`

- **Repository:** https://github.com/Mr-Kumar-Abhishek/moto-razr-v3
- **Reference:** [Throwback Tech Thursday: Moto RAZR V3 — An Icon Revisited (Gizmochina)](https://www.gizmochina.com/2019/07/25/throwback-tech-thursday-moto-razr-v3-icon-revisited/)
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `Cargo.lock`, `docs/COCOMO-2000-REPORT.md`

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Rust (`crates/*`) | 26 | 2,084 | 251 | 49 | **1,784** |
| Linker, Manifests, Makefile & CI | 9 | 290 | 38 | 0 | **252** |
| Markdown Docs (`README.md`) | 1 | 41 | 10 | 0 | **31** |
| Other Config (`.gitignore`, `LICENSE`) | 2 | 22 | 4 | 0 | **18** |
| **Code, Configs & Build Subtotal** | **35** | — | — | — | **2,036** |
| **All Tracked Text Total** | **38** | — | — | — | **2,085** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 2.036$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 2.036 | 5.06 | 769.6 | 4.63 | 1.09 | **$56,998** | **48,44,815** |
| Basic COCOMO 81 — Semi-Detached | 2.036 | 6.65 | 1,011.1 | 4.85 | 1.37 | **$74,883** | **63,65,048** |
| COCOMO II.2000 — Nominal | 2.036 | 6.43 | 976.7 | 6.63 | 0.97 | **$72,334** | **61,48,364** |
| COCOMO II.2000 — Classical Calibrated | 2.036 | 2.83 | 430.0 | 5.03 | 0.56 | **$31,847** | **27,06,986** |
| COCOMO II.2000 — AI-Tools Calibrated | 2.036 | 1.20 | 182.1 | 3.87 | 0.31 | **$13,483** | **11,46,055** |

### B. All Tracked Text ($K = 2.085$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 2.085 | 5.19 | 789.1 | 4.67 | 1.11 | **$58,439** | **49,67,317** |
| Basic COCOMO 81 — Semi-Detached | 2.085 | 6.83 | 1,038.4 | 4.90 | 1.39 | **$76,904** | **65,36,862** |
| COCOMO II.2000 — Nominal | 2.085 | 6.60 | 1,002.6 | 6.69 | 0.99 | **$74,250** | **63,11,282** |
| COCOMO II.2000 — Classical Calibrated | 2.085 | 2.90 | 440.6 | 5.07 | 0.57 | **$32,633** | **27,73,823** |
| COCOMO II.2000 — AI-Tools Calibrated | 2.085 | 1.23 | 186.3 | 3.89 | 0.31 | **$13,795** | **11,72,582** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **2,036 SLOC** (`35` files) | **2,085 SLOC** (`38` files) |
| **COCOMO II.2000 — Nominal** | **6.43 PM** · 6.63 mo · **$72,334** (`61,48,364 INR`) | 6.60 PM · 6.69 mo · **$74,250** (`63,11,282 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **2.83 PM** · 5.03 mo · **$31,847** (`27,06,986 INR`) | 2.90 PM · 5.07 mo · **$32,633** (`27,73,823 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **1.20 PM** · 3.87 mo · **$13,483** (`11,46,055 INR`) | 1.23 PM · 3.89 mo · **$13,795** (`11,72,582 INR`) |

---

## 4. Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`, `Cost_INR = Cost_USD × 85`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
- **AI-Tools Calibrated:** `ΣSF = 5.22`, `E_exp = 0.9622`, `F = 0.29044`, `EAF = 0.205543` (`TOOL = Very High`)

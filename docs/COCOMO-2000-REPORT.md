# COCOMO II.2000 & COCOMO 81 Engineering Report — IQ City Print Hub (`cyberia-org/iq-city-print-hub`)

- **Repository**: `https://github.com/cyberia-org/iq-city-print-hub`
- **Live Site**: `https://cyberia-org.github.io/iq-city-print-hub/`
- **Stack**: Pure Rust + WebAssembly (`wasm-bindgen`), Responsive HTML5/CSS3, Self-Hosted Multi-Resolution Site Photography
- **Cost Rate**: `$11,250 / Person-Month` (`85 INR = 1 USD`, `152 Hours / PM`)

## Executive Summary

| Executive Metric | Code & Configs Only (`994 SLOC`) | All Tracked Text (`1,034 SLOC`) |
| :--- | ---: | ---: |
| **Codebase Size** | **994 SLOC** (10 files) | **1,034 SLOC** (13 files) |
| **COCOMO II.2000 — Nominal** | `2.92 PM` · `5.16 mo` · **$32,857** (`27,92,831 INR`) | `3.05 PM` · `5.23 mo` · **$34,314** (`29,16,668 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | `1.38 PM` · `4.07 mo` · **$15,519** (`13,19,095 INR`) | `1.44 PM` · `4.12 mo` · **$16,207** (`13,77,585 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | `0.62 PM` · `3.15 mo` · **$6,979** (`5,93,236 INR`) | `0.65 PM` · `3.20 mo` · **$7,289** (`6,19,541 INR`) |

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | SLOC |
| :--- | ---: | ---: |
| Web Frontend (`web/index.html`, `web/styles.css`, `web/app.js`) | 3 | **626** |
| Rust (`crates/print-core`, `crates/print-wasm`) | 2 | **287** |
| Manifests & CI/CD (`Cargo.toml`, `crates/*/Cargo.toml`, `.github/workflows/*`) | 5 | **81** |
| Markdown & Metadata (`README.md`, `.gitignore`, `LICENSE`) | 3 | **40** |
| **Code, Configs & Build Subtotal** | **10** | **994** |
| **All Tracked Text Total** | **13** | **1,034** |

## 2. COCOMO II.2000 & COCOMO 81 Estimates — Code & Configs (`K = 0.994 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.994 | 2.38 | 362.5 | 3.48 | 0.69 | **$26,830** | **22,80,544** |
| Basic COCOMO 81 — Semi-Detached | 0.994 | 2.98 | 452.9 | 3.66 | 0.81 | **$33,523** | **28,49,479** |
| COCOMO II.2000 — Nominal | 0.994 | 2.92 | 443.9 | 5.16 | 0.57 | **$32,857** | **27,92,831** |
| COCOMO II.2000 — Classical Calibrated | 0.994 | 1.38 | 209.7 | 4.07 | 0.34 | **$15,519** | **13,19,095** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.994** | **0.62** | **94.3** | **3.15** | **0.20** | **$6,979** | **5,93,236** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates — All Tracked Text (`K = 1.034 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.034 | 2.49 | 377.8 | 3.53 | 0.70 | **$27,965** | **23,77,000** |
| Basic COCOMO 81 — Semi-Detached | 1.034 | 3.11 | 473.4 | 3.72 | 0.84 | **$35,038** | **29,78,213** |
| COCOMO II.2000 — Nominal | 1.034 | 3.05 | 463.6 | 5.23 | 0.58 | **$34,314** | **29,16,668** |
| COCOMO II.2000 — Classical Calibrated | 1.034 | 1.44 | 219.0 | 4.12 | 0.35 | **$16,207** | **13,77,585** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **1.034** | **0.65** | **98.5** | **3.20** | **0.20** | **$7,289** | **6,19,541** |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **2** attributed AI session(s) and enriched via `gh` for `cyberia-org/iq-city-print-hub`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/iq-city-print-hub`](https://github.com/cyberia-org/iq-city-print-hub) (Public, `326 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **2** |
| **Deduplicated Brain Data** | **0.98 MB** (`1,001.4 KB`) |
| **Raw Brain On-Disk Footprint** | 1.26 MB (`1,291.1 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **16,654** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `1.12 KB/SLOC` (`18.7 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `3.07x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$6,088** (`5,17,454 INR`, `0.54 PM`) |
| **Brain-Weighted Pro LLM Allocation (1.15% share)** | **$4** (`345 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 146.8 KB | 0.14 MB | 14.7% |
| Steps, Tasks & Messages | 69.4 KB | 0.07 MB | 6.9% |
| Scratch Scripts (`scratch/`) | 116.2 KB | 0.11 MB | 11.6% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 669.0 KB | 0.65 MB | 66.8% |

<!-- END_BRAIN_DATA_ADDENDUM -->

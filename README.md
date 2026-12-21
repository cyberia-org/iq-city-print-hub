# IQ City Print Hub (`cyberia-org/iq-city-print-hub`)

Pure Rust + WebAssembly (`wasm-bindgen`) responsive landing page for **IQ City Print Hub** (`Mohunbagan Ave, Durgapur, West Bengal 713206`).

- **Live Site**: https://cyberia-org.github.io/iq-city-print-hub/
- **COCOMO II.2000 Web Report**: https://cyberia-org.github.io/iq-city-print-hub/cocomo.html
- **COCOMO II.2000 Markdown Report**: [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md)
- **Google Maps**: https://maps.app.goo.gl/BpTaQtFvfiJQuEwWA

## Verify Locally

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

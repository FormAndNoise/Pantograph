<div align="center">

<img src="brand/pantograph_social_preview.png" alt="Pantograph Social Preview Banner" width="100%" />

# Pantograph

### Windows batch image processing and vector tracing, powered by a dependency-free Rust tracing engine.

By **Aarik Wells · [Form & Noise](https://github.com/FormAndNoise)**

[![Platform: Windows](https://img.shields.io/badge/Platform-Windows-D45500?style=flat-square)](https://github.com/FormAndNoise/Pantograph)
[![Rust Engine](https://img.shields.io/badge/Engine-Rust%20vpipe--cli-0B0B0B?style=flat-square&logo=rust&logoColor=white)](lineforge_engine/Cargo.toml)
[![Python 3.10+](https://img.shields.io/badge/UI-Python%203.10%2B%20%2F%20CustomTkinter-3776AB?style=flat-square&logo=python&logoColor=white)](requirements.txt)
[![License: MIT](https://img.shields.io/badge/License-MIT-D45500.svg?style=flat-square)](LICENSE)

</div>

---

## What It Does

Pantograph is a Windows desktop utility for batch image preprocessing, square padding, icon round-tripping, and raster-to-vector tracing. It pairs a CustomTkinter interface with a self-contained Rust tracing engine (`vpipe-cli`) that has zero third-party crate dependencies—no ImageMagick, Potrace, or Inkscape installation is needed.

<div align="center">
  <img src="brand/pantograph_lockup_dark.png" alt="Pantograph Lockup" width="80%" />
</div>

## What Works Today

- **Modular batch pipeline**: Run single files, folders, or recursive folder trees through independent toggleable stages (Preprocess, Pad, Trace to Vector, Export to Raster, and ICO Round-Trip).
- **Native Rust vector tracer (`vpipe-cli`)**: Compiles cleanly with `cargo build --release` and outputs SVG, PDF, or EPS directly, plus optional PNG rasterization.
- **Pillow preprocessing and ICO round-tripping**: Grayscale, auto-level, contrast stretch, median filter, blur, negate, threshold, square padding, and multi-frame `.ico` extraction/rebuilding.
- **Release packaging script**: `build_release.ps1` compiles `vpipe-cli.exe` and packages the app into `dist_release\Pantograph.exe` via PyInstaller.

*Naming note: Pantograph was originally developed as LineForge. The user-facing app and release executable use the Pantograph name; the internal Python package (`lineforge/`) and Rust crate (`lineforge_engine/`) retain their original directory names to keep existing module imports and build paths intact.*

## How It Was Tested

- **Rust unit tests (CI verified)**: All 5 tests in `lineforge_engine/src/test_vectors.rs` pass (`cargo test` in `lineforge_engine/`: `test_rgba_to_grayscale`, `test_trace_flat`, `test_trace_curved`, `test_svg_export`, `test_eps_export`) with zero compiler warnings, verified locally and in [GitHub Actions](https://github.com/FormAndNoise/Pantograph/actions).
- **Python & engine integration smoke test (CI verified)**: GitHub Actions runs `compileall`, imports `lineforge.settings` and `lineforge.pipeline`, builds `vpipe-cli`, and verifies end-to-end SVG, PDF, and EPS generation on a synthetic test raster.
- **Manual batch runs**: Tested on Windows against PNG, JPG, WEBP, and ICO icon/artwork folders, checking stage outputs in `output/` and timestamped run logs in `logs/`.

---

## Building and Running

### Prerequisites

- **Windows 10/11**
- **Python 3.10+** (`python` or `py` on `PATH`)
- **Rust & Cargo** (to compile `vpipe-cli.exe`)

### Option A: Build a Standalone Release Executable

Run the PowerShell build script from the repository root:

```powershell
.\build_release.ps1
```

This script:
1. Compiles the Rust crate in `lineforge_engine/` in release mode.
2. Copies the compiled binary to `bin\vpipe-cli.exe`.
3. Installs Python dependencies from `requirements.txt` and PyInstaller.
4. Packages the GUI, assets, and Rust binary into `dist_release\Pantograph.exe`.

### Option B: Run From Source

1. Build the Rust engine:
   ```powershell
   cd lineforge_engine
   cargo build --release
   cd ..
   ```
2. Copy the binary into `bin\`:
   ```powershell
   if (!(Test-Path bin)) { New-Item -ItemType Directory -Path bin }
   Copy-Item lineforge_engine\target\release\vpipe-cli.exe bin\vpipe-cli.exe
   ```
3. Install Python dependencies:
   ```powershell
   pip install -r requirements.txt
   ```
4. Launch Pantograph:
   ```powershell
   python main.py
   ```

---

## Supported Inputs & Pipeline Stages

**Input formats**: PNG, JPG/JPEG, WEBP, BMP, TIFF, and ICO (optional frame extraction).  
**Input modes**: Single file, folder, or recursive folder.

Each stage can be enabled or disabled independently:

1. **Preprocess** (`output/01_preprocessed/`): Grayscale, auto-level, contrast stretch, median filter, blur, negate, and threshold via Pillow.
2. **Pad** (`output/02_padded/`): Square resize with white, black, or transparent background; PNG or JPG output with JPEG quality control.
3. **Trace to Vector** (`output/03_vector/`): Native Rust `vpipe-cli` tracing with threshold cutoff, invert-before-threshold, turdsize speckle filter, smooth/flat toggle (`--flat`), and `svg`, `pdf`, or `eps` output.
4. **Export to Raster** (`output/04_export_png/`, optional): Renders PNG copies directly from the Rust engine.
5. **ICO Round-Trip** (`output/05_ico/`, optional): Extracts `.ico` frames to `output/_ico_frames/`, runs selected stages, and rebuilds `.ico` files.

Each run writes a timestamped log file under `logs/`, with UI buttons to open the output folder, open the latest log, or clear logs.

---

## Role & Development Method

**Aarik Wells · [Form & Noise](https://github.com/FormAndNoise)**

I directed the product design, technical constraints, workflows, and verification for this project. AI systems generated the source code; I do not hand-write the implementation. I test each build against real workflows, log failures, and direct remediation—often using independent cross-model reviews as an extra check, not a guarantee.

## License

[MIT License](LICENSE) — Copyright (c) 2026 Aarik Wells (Form & Noise).

# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust library crate named `latex_to_pdf` that converts LaTeX strings to PDF files using the `tectonic` crate. The main function `generate_pdf_from_latex` takes a LaTeX string and output path, then generates a PDF file.

## Common Commands

### Building and Testing
- `cargo build` - Build the library
- `cargo test` - Run all tests
- `cargo test it_works` - Run a specific test
- `cargo check` - Check code without building
- `cargo clippy` - Run linter
- `cargo fmt` - Format code

### Development
- `cargo doc --open` - Generate and open documentation
- `cargo clean` - Clean build artifacts

### Prerequisites

Before building, install system dependencies on macOS:
```bash
brew install pkg-config icu4c harfbuzz graphite2
```

## Project Structure

- `src/lib.rs` - Main library file with `generate_pdf_from_latex` function
- `Cargo.toml` - Project configuration with tectonic dependency
- `.cargo/config.toml` - Build configuration for macOS compilation

## Architecture Notes

The library exports a single main function:
- `generate_pdf_from_latex(latex_content: &str, output_path: &str) -> Result<(), Box<dyn std::error::Error>>`

This function uses `tectonic::latex_to_pdf` internally to convert LaTeX strings to PDF bytes, then writes the result to the specified file path. The `.cargo/config.toml` file contains necessary compiler flags for macOS to properly link with Homebrew-installed dependencies.
# Majorsilence Reporting — Rust Wrapper

In-process Rust wrapper for the Majorsilence Reporting `rdlnative` shared library.

The reporting engine runs inside your process via FFI — no subprocess is spawned and no .NET runtime needs to be installed on the host.

**Rust 2021 edition** (Rust 1.65 or later recommended).

---

## Setup

### Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustc --version
```

Or update an existing installation:

```bash
rustup update stable
```

### Add to your project

Published on [crates.io](https://crates.io/crates/majorsilence-reporting) (once released).

```toml
# Cargo.toml
[dependencies]
majorsilence-reporting = { path = "/path/to/reporting-rust" }
# or once published to crates.io:
# majorsilence-reporting = "27.0.0-alpha.16"
```

### The native library

The `rdlnative` library is downloaded when the crate is built, from the matching [Reporting release](https://github.com/majorsilence/Reporting/releases), and checked against a checksum in the crate. `RdlLibrary::load_bundled` finds it. There are libraries for Linux (x64 and arm64, glibc), macOS (Intel and Apple silicon) and Windows (x64 and arm64).

To build without the download, set `RDLNATIVE_LIB` to your own copy, or turn the feature off with `default-features = false` and use `RdlLibrary::load` with a path.

**Shipping your program:** the downloaded library stays in Cargo's target directory. Copy the directory `RdlLibrary::bundled_dir()` returns next to your executable, as `native`; `load_bundled` looks there first.

On Linux the library needs glibc 2.34 or later (Ubuntu 22.04, Debian 12, RHEL 9) and ICU and fontconfig: `apt-get install libicu-dev libfontconfig1`. Without ICU the process is terminated on first use; if you cannot install it, set `DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1` in the environment before starting it.

---

## Usage

```rust
use majorsilence_reporting::RdlLibrary;

// Load once per process. On Linux/macOS, sibling .so/.dylib files are
// pre-loaded with RTLD_GLOBAL so .NET's P/Invoke resolver can find them.
let lib = RdlLibrary::load_bundled()?;

let mut rpt = lib.report("/path/to/report.rdl");
rpt.set_connection_string("Data Source=/path/to/northwindEF.db");
rpt.set_parameter("Country", "Germany");

// Export to a file
rpt.export("pdf", "/tmp/output.pdf")?;

// Export to memory (Vec<u8>) — no temp file written
let bytes: Vec<u8> = rpt.export_to_memory("pdf")?;
```

### In-memory data (no database)

Supply rows directly, bypassing any database query:

```rust
use std::collections::HashMap;
use majorsilence_reporting::RdlLibrary;

let lib = RdlLibrary::load_bundled()?;
let mut rpt = lib.report("/path/to/SalesReport.rdl");

rpt.add_data("Data", vec![
    HashMap::from([
        ("Product".into(), "Chai".into()),
        ("Amount".into(),  "1250.00".into()),
    ]),
    HashMap::from([
        ("Product".into(), "Chang".into()),
        ("Amount".into(),  "980.50".into()),
    ]),
]);

let bytes = rpt.export_to_memory("pdf")?;
```

`add_data` enables `SkipDatabaseSchemaValidation` automatically — no connection string is needed.

### Cloning the library handle

`RdlLibrary` is cheap to clone (`Arc`-backed) and can be shared across threads:

```rust
let lib = RdlLibrary::load_bundled()?;
let lib2 = lib.clone();

std::thread::spawn(move || {
    let mut rpt = lib2.report("/path/to/report.rdl");
    // ...
});
```

---

## Supported export formats

| Format | Description |
|---|---|
| `pdf` | PDF (default if format is unrecognised) |
| `csv` | Comma-separated values |
| `xlsx` | Excel workbook |
| `xlsx_table` | Excel workbook (table style) |
| `xml` | XML |
| `rtf` | Rich Text Format |
| `tif` | TIFF image |
| `tifb` | TIFF image (black & white) |
| `html` | HTML |
| `mht` | MHTML |

---

## Running the tests

The integration tests require a published `rdlnative` shared library and the sample RDL/database files from the main Reporting repository.

```bash
# Build the native library first (from the main Reporting repo)
dotnet publish RdlNative -c Release-DrawingCompat -r linux-x64 -f net10.0 \
    --self-contained true -p:PublishAot=true \
    -o /tmp/rdlnative-pub

# Run tests
RDLNATIVE_LIB=/tmp/rdlnative-pub/rdlnative.so \
REPORTING_REPO_ROOT=/path/to/Reporting \
    cargo test
```

On macOS replace `linux-x64` with `osx-arm64` (or `osx-x64`) and `rdlnative.so` with `rdlnative.dylib`.

Tests are skipped gracefully when `RDLNATIVE_LIB` or `REPORTING_REPO_ROOT` are not set.

---

## Running the examples

```bash
RDLNATIVE_LIB=/tmp/rdlnative-pub/rdlnative.so \
REPORTING_REPO_ROOT=/path/to/Reporting \
    cargo run --example test1

cargo run --example test2_parameters
cargo run --example test3_streaming
```

Examples:

- `test1` — basic PDF export to a file
- `test2_parameters` — passing report parameters
- `test3_streaming` — `export_to_memory` for in-memory bytes, plus `add_data`

---

## License

Available under your choice of MIT, Apache 2.0, or BSD-3-Clause — see `LICENSE-MIT`, `LICENSE-APACHE`, `LICENSE-BSD`.

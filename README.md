# depedency-vuln-check

A small command-line tool that scans a project's lockfiles and reports dependencies with known vulnerabilities, using the free [OSV.dev](https://osv.dev) database.

## 1. Overview

Point the tool at a project folder (or a single lockfile). It:

1. **Discovers** every supported lockfile under the folder, recursively. It skips `node_modules`, `.git`, `target` and `vendor`, and it does not follow symlinks.
2. **Parses** each lockfile into a list of `name@version` packages tagged with their OSV ecosystem.
3. **Queries** the OSV batch API (`https://api.osv.dev/v1/querybatch`), up to 1000 packages per request.
4. **Reports** each vulnerable package with its OSV advisory IDs and links.

It needs no API key and no config file. The only network call goes to `api.osv.dev`.

### Supported ecosystems and files

| Ecosystem (`--only` name) | Files |
|---|---|
| `npm` | `package-lock.json`, `npm-shrinkwrap.json`, `yarn.lock`, `pnpm-lock.yaml`, `bun.lock` |
| `PyPI` | `Pipfile.lock`, `poetry.lock`, `uv.lock`, `pdm.lock`, `pylock.*.toml`, `requirements*.txt` |
| `Maven` | `gradle.lockfile`, `buildscript-gradle.lockfile`, `verification-metadata.xml`, `pom.xml` |
| `Go` | `go.mod` |
| `crates.io` | `Cargo.lock` |
| `Packagist` | `composer.lock` |
| `RubyGems` | `Gemfile.lock`, `gems.locked` |
| `NuGet` | `packages.lock.json`, `packages.config`, `*.deps.json` |
| `Pub` | `pubspec.lock`, `package_config.json` |
| `Hex` | `mix.lock` |
| `ConanCenter` | `conan.lock` (v1 and v2) |
| `Hackage` | `cabal.project.freeze`, `stack.yaml.lock` |
| `CRAN` | `renv.lock` |

### Exit codes

The exit codes are designed for CI, so a failed scan never looks like a clean one:

| Code | Meaning |
|---|---|
| `0` | No known vulnerabilities found |
| `1` | At least one vulnerable package found |
| `2` | Error: no lockfiles found, a parse failure, a network error, or `--only` matched nothing |

## 2. Module layout

```
src/
├── main.rs          CLI (clap): parses arguments, runs the scan loop, sets the exit code
├── discover.rs      Walks the folder and maps each file name to its parser (parser_for)
├── model.rs         Package { name, version, ecosystem }
├── osv.rs           Batched queries to the OSV API (1000 packages per request)
├── report.rs        Prints the findings for each lockfile
└── parsers/
    ├── mod.rs       Shared helpers: toml_array, yaml_key, and small XML helpers
    ├── npm/         package_lock, yarn_lock, pnpm_lock, bun_lock
    ├── pypi/        pipfile_lock, poetry_lock, uv_lock, pdm_lock, pylock_toml, requirements_txt
    ├── maven/       gradle_lockfile, buildscript_gradle_lockfile, verification_metadata, pom_xml
    ├── go/          go_mod
    ├── crates_io/   cargo_lock
    ├── packagist/   composer_lock
    ├── rubygems/    gemfile_lock
    ├── nuget/       packages_lock_json, packages_config, deps_json
    ├── pub_dev/     pubspec_lock, package_config_json
    ├── hex/         mix_lock
    ├── conan/       conan_lock
    ├── hackage/     cabal_freeze, stack_yaml_lock
    └── cran/        renv_lock
```

**Data flow:** `discover::find` → `parsers::<eco>::<format>::parse` → sort and deduplicate → `osv::query` → `report::print`.

Every parser has the same signature:

```rust
pub fn parse(contents: &str) -> Result<Vec<Package>, String>
```

### Adding a new lockfile format

1. Create `src/parsers/<ecosystem>/<format>.rs` with a `parse` function using the signature above. Set `ecosystem` to the [OSV ecosystem name](https://ossf.github.io/osv-schema/#affectedpackage-field).
2. Declare it with `pub mod <format>;` in that folder's `mod.rs`. For a new ecosystem, also add a module in `src/parsers/mod.rs`.
3. Add a match arm for the file name in `parser_for` in `src/discover.rs`.

## 3. How to install Rust

The project uses **Rust edition 2024**, so it needs **Rust 1.85 or newer**.

### Linux / macOS

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### Windows

Download and run `rustup-init.exe` from <https://rustup.rs>. When the installer asks, also install the Visual Studio C++ Build Tools.

### Verify the installation

```bash
rustc --version
cargo --version
```

If you already have Rust installed, update it with `rustup update`.

## 4. How to use the script

### Build

```bash
git clone https://github.com/stefanFilbert/depedency-vuln-check.git depedency-vuln-check
cd depedency-vuln-check
cargo build --release
```

The binary is written to `target/release/depedency-vuln-check`. To put it on your `PATH`, run:

```bash
cargo install --path .
```

### Run

```bash
# Scan the current folder (recursively)
depedency-vuln-check

# Scan a specific project folder
depedency-vuln-check /path/to/project

# Scan a single lockfile
depedency-vuln-check /path/to/project/package-lock.json

# Only check some ecosystems (comma-separated, case-insensitive)
depedency-vuln-check /path/to/project --only npm,PyPI

# Without installing, through cargo
cargo run --release -- /path/to/project
```

### Options

```
Usage: depedency-vuln-check [OPTIONS] [PATH]

Arguments:
  [PATH]  Project folder or a single lockfile [default: .]

Options:
      --only <ONLY>  Only check these OSV ecosystems, e.g. --only npm,PyPI (default: all)
  -h, --help         Print help
  -V, --version      Print version
```

### Example output

Clean lockfile:

```
Cargo.lock: 126 packages, 0 vulnerable
```

Lockfile with findings (illustrative; the IDs you see depend on the OSV data at the time you run it):

```
web/package-lock.json: 412 packages, 1 vulnerable
  lodash@4.17.20 (npm)
    GHSA-29mw-wpgm-hmr9  https://osv.dev/vulnerability/GHSA-29mw-wpgm-hmr9
    GHSA-35jh-r3h4-6jhm  https://osv.dev/vulnerability/GHSA-35jh-r3h4-6jhm
```

### Use in CI

The tool exits with code `1` when it finds vulnerabilities, so you can use it directly as a CI step:

```yaml
# GitHub Actions example
- name: Check dependencies for known vulnerabilities
  run: |
    cargo install --git https://github.com/stefanFilbert/depedency-vuln-check.git
    depedency-vuln-check .
```

### Known limitations

- Only pinned versions from lockfiles are checked. Version ranges in manifests (such as `package.json`) are not resolved.
- If a single package has a very large number of advisories, only the first page of OSV results is shown.

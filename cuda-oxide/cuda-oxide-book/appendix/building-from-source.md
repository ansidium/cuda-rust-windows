# Building from Source

Setting up a contributor checkout of `ansidium/cuda-rust-windows` to hack on cuda-oxide, run the test suites, or build this book locally. If you only want to write and run kernels in your own project, start with [Installation](../getting-started/installation.md) and [Writing Your First Kernel](../getting-started/hello-gpu.md).

---

## Requirements

| Dependency       | Version                                                 | Purpose                                                           |
|:-----------------|:--------------------------------------------------------|:------------------------------------------------------------------|
| **OS**           | Linux (x86_64 / aarch64) or Windows 10 22H2/11 (x86_64 MSVC) | See [Windows Setup](../getting-started/windows.md) for MSVC steps |
| **Rust**         | 1.99.1 (pinned stable)                                  | Compiler + rustc-dev and llvm-tools (LLVM 23 NVPTX)               |
| **CUDA Toolkit** | 13.0+ (with `curand.h`)                                 | Driver headers, nvcc, ptxas, libNVVM, nvJitLink                   |
| **Clang**        | 21+ (`clang-21` + headers)                              | Required by `bindgen` when building cuda-bindings                 |
| **Lean 4**       | v4.33.1 (optional)                                      | Needed only for `#[verify]` kernels and `just check-lean`         |

Both `cuda-oxide/.devcontainer/` and `nix develop` (inside cuda-oxide/) preinstall the exact Rust, CUDA, Clang, LLVM, and Lean 4 versions automatically.

---

## Clone and Toolchain Pin

```bash
git clone https://github.com/ansidium/cuda-rust-windows.git
cd cuda-rust-windows/cuda-oxide
```

`cuda-oxide/rust-toolchain.toml` pins the exact stable release and components, which rustup installs automatically when you run any cargo command inside cuda-oxide/:

```toml
# cuda-oxide/rust-toolchain.toml
[toolchain]
channel = "1.99.1"
components = ["rust-src", "rustc-dev", "rust-analyzer", "clippy", "rustfmt", "llvm-tools"]
```

Manual install if needed:

```bash
rustup toolchain install 1.99.1
rustup component add rust-src rustc-dev rust-analyzer clippy rustfmt llvm-tools --toolchain 1.99.1
```

If you want `#[verify]` proof checks locally without Nix or the Dev Container, install Elan with the pinned Lean 4 toolchain:

```bash
curl -sSf https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh \
  | sh -s -- -y --default-toolchain leanprover/lean4:v4.33.1
export PATH="$HOME/.elan/bin:$PATH"
```

---

## Workspace Layout

`ansidium/cuda-rust-windows` has three separate Cargo workspaces (plus rustc-codegen-cuda, which has its own `[workspace]` because it links rustc_private):

```text
cuda-rust-windows/
├── Cargo.toml                  # Shared host workspace (cuda-bindings, cuda-core, cuda-async, cuda-repr)
├── cutile-rs/                  # Tile programming model workspace
└── cuda-oxide/                 # Native SIMT & cute-rs workspace (run SIMT commands from here)
    ├── Cargo.toml
    ├── Justfile                # Contributor test, lint, guard, Lean, and book recipes
    ├── rust-toolchain.toml     # Pinned stable Rust 1.99.1
    ├── crates/                 # Compiler, CLI (cargo-oxide), device/host libs, and 200+ examples
    ├── examples/               # Speed-of-light GEMM and #[verify] safe_* examples
    ├── models/                 # Full Native SIMT model pipelines (nemotron3_moe, ...)
    ├── cute-rs-preview/        # cute-layout, cute-rs, cutlass-primitives, dialect-cute, examples, models
    ├── oxide-proofs-preview/   # Lean 4 formal verification library (Mir/, Contracts/, Proofs/)
    ├── intrinsics/             # Intrinsic overlays, ABI ledger, and generated catalog
    └── cuda-oxide-book/        # This book (Sphinx + MyST Markdown)
```

---

## Building, Testing, and Checking

Run the SIMT commands from `cuda-oxide/`. On Linux, install the CLI from your checkout so it matches the compiler sources.

```bash
cargo +1.99.1 install --locked --path crates/cargo-oxide

# Validate environment and run a smoke example (requires a GPU)
cargo oxide doctor
cargo oxide run vecadd

# Unit tests that need no CUDA toolkit or GPU
just test

# Toolkit-dependent tests (needs cuda.h, no GPU driver required)
just test-cuda

# Full pre-PR gate: fmt, clippy, unit tests, repo guards, intrinsics, rustdoc
just check

# Lean 4 formal verification suite (when touching lean-exporter or oxide-proofs-preview)
just check-lean
```

On Windows MSVC, run these checks from `cuda-oxide/`:

```powershell
cargo build --locked -p cargo-oxide
cargo test -p oxide-artifacts --features object
.\target\debug\cargo-oxide.exe doctor
.\target\debug\cargo-oxide.exe build vecadd
.\target\debug\cargo-oxide.exe run vecadd
.\scripts\smoketest.ps1
```

Use `.\scripts\smoketest.ps1 -BuildOnly` on machines without an NVIDIA GPU.

---

## Building the Book and Rustdoc

`just book` creates a cached Python virtualenv under `cuda-oxide-book/_build/venv` and runs Sphinx with warnings treated as errors (`-W`), matching CI:

```bash
cd cuda-oxide
just book
```

For live-reload editing on `http://localhost:8000`:

```bash
cd cuda-oxide/cuda-oxide-book
make setup
source .venv/bin/activate
make livehtml
```

To build API rustdoc locally:

```bash
cd cuda-oxide
cargo doc --no-deps --open
```

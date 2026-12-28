# Target Sheet: `tjdevries/vim9jit`

## 1. Repository & Upstream Policy

- **Upstream URL:** `https://github.com/tjdevries/vim9jit`
- **Fork URL:** `https://github.com/offlineartisan/vim9jit`
- **Base commit audited:** `4fc236e` (`upstream/master`)
- **Effective license:** Permissive **MIT License** (root `LICENSE`, Copyright (c) 2020 TJ DeVries). Per-file header audit across `Cargo.toml`, `src/`, `crates/`, and `lua/` confirmed zero copyleft/GPL/LGPL/AGPL/MPL headers or optional copyleft build flags.
- **PR base branch:** `master`
- **Branch / commit conventions:** Conventional commits (`perf(lexer): ...`, `perf(parser): ...`, `fix(...): ...`) observed in `git log`.
- **AI policy:** None present in repository (`README.md`, `.github/`, no `CONTRIBUTING.md` or PR template). Standard `rattlecage-pr` AI disclosure applies.
- **Issue-first rule:** None present.
- **Toolchain & CI gates (`.github/workflows/ci.yml`, `rust-toolchain.toml`):**
  - Pinned toolchain in `rust-toolchain.toml`: `1.72.0` (components: `rustfmt`, `cargo`, `rust-analyzer`, `rust-std`, `clippy`).
  - CI runs:
    1. `cargo fmt --check`
    2. `cargo clippy --workspace -- -Dwarnings`
    3. `cargo build --workspace`
    4. `cargo test --workspace` (includes `insta` snapshots in `vim9-lexer`, `vim9-parser`, `vim9-gen`, plus headless Neovim + `plenary.nvim` busted tests in `vim9-gen`)
- **Coding conventions:** Rust 2021 edition, standard library + `anyhow` (no new external dependencies), standard `rustfmt` (no `rustfmt.toml`).
- **Work in flight (open PRs on `tjdevries/vim9jit`):**
  - PR #55 (`ci: bump actions/cache from 4 to 5`) — touches `.github/workflows/release.yml` only.
  - PR #54 (`ci: bump actions/checkout from 5 to 6`) — touches `.github/workflows/ci.yml`, `release.yml` only.
  - PR #53 (`perf: allocate less when printing`) — touches `crates/vim9-lexer/src/lib.rs` lines 6 (`use std::fmt::Write`), 80–92 (`Display for TokenText`), 103–112 (`TokenText::equals`), and 1054–1075 (`snapshot_lexing`). **Our PRs must remain completely disjoint from these lines so there is zero duplication or merge conflict.**

## 2. Intended Execution Environments & Build Matrix

| Target / Preset | Hot-Path Backend | Compiler / Arch | Default FP Contraction | Stack Constraints | Verification Method |
|---|---|---|---|---|---|
| Linux x86-64 release (`cargo build --release`) | Native Rust (`vim9-lexer`, `vim9-parser`, `vim9-gen`) | `rustc 1.72.0` (`x86_64-unknown-linux-gnu`), opt-level 3 | N/A (exact integer / byte / token logic) | Standard OS thread stack (8 MB) | **Run** natively on AMD Ryzen 9 7900X3D |
| Linux x86-64 debug (`cargo test --workspace`) | Native Rust + Neovim headless busted tests | `rustc 1.72.0` (`x86_64-unknown-linux-gnu`) | N/A | Standard OS thread stack | **Run** natively |
| macOS / ARM64 (`aarch64-apple-darwin`) | Native Rust | `rustc` | N/A | Standard OS thread stack | **Not tested** (linked remote Mac unreachable) |
| Windows x86-64 | Native Rust | `rustc` | N/A | Standard OS thread stack | **Not tested** |

## 3. Configuration Options

| Option | Default | Effect on output | Effect on speed or memory | Upstream tests that build it |
|---|---|---|---|---|
| Cargo profile `dev` | Default for `cargo test` | Identical | Unoptimized | `cargo test --workspace` |
| Cargo profile `release` | Used in `.github/workflows/release.yml` | Identical | `-C opt-level=3` | `cargo build --workspace --release` |
| Crate features | None (`[features]` empty across all workspace crates) | N/A | N/A | Default workspace build |

## 4. Shipped-Build Impact Truth Table

| File touched | Executed by shipped `vim9jit` binary? | Executed by `vim9-lexer` / `vim9-parser` / `vim9-gen` crates? | Bypassed by any backend? |
|---|---|---|---|
| `crates/vim9-lexer/src/lib.rs` | Yes (every input file lexed via `Lexer::new` + `next_token`) | Yes (all lexer, parser, and gen callers) | No |
| `crates/vim9-parser/src/lib.rs`, `cmds/cmd_if.rs`, `cmds/cmd_try.rs` | Yes (every input file parsed via `Parser::parse_program`) | Yes (`vim9-parser`, `vim9-gen`, `vim9jit` CLI) | No |

Note on end-to-end `vim9_gen::generate`: `generate()` runs `Lexer` + `Parser` + `eval` + two `stylua_lib::format_code` passes (`crates/format/src/lib.rs`). `stylua_lib` dominates wall-clock time on small files (`~11 ms` vs `~0.19 ms` for lex+parse+eval on `cfilter.vim`), so speedups are reported transparently for both the lexer/parser stage and end-to-end `generate`.

## 5. Exactness & Algorithmic Contract

- **Regime A (Exact integer / discrete state-machine equivalence, 0 error):**
  - **Previous implementation (compatibility reference):** Frozen SHA-256 digests of `snapshot_lexing`, `snapshot_parsing`, and `vim9_gen::generate` on unmodified `upstream/master` (`4fc236e`), plus full `cargo test --workspace` (`insta` snapshots + Neovim busted tests).
  - **Independent reference (accuracy reference):**
    - For span row/column mapping: pure mathematical definition `row = max { i | lines[i] <= pos }` (with error iff `pos >= lines.last()`) and `col = pos - lines[row]`.
    - For keyword classification: exact Unicode scalar array equality against `["true", "false", "null", "is", "isnot", "normal"]`.
    - For parser lookahead (`peek_info`): exact first-index definition over token-kind sequences (`next = k[1]`, `post_ws = first k[i] (i>=1) with !is_ws`, `post_comment = first k[i] (i>=1) with !is_ws && != Comment`, `skipped = (selected_idx != 1)`).

## 6. Stack Frame Budget

- Pure safe Rust with O(1) small stack frames (no large stack arrays; only fixed scalar locals / `[char; N]` constants in static rodata).

## 7. Role of Rattle on Each Target

- **x86-64 Linux:** Standalone Bazel module under `rattle_opt/` proves total functional equivalence (`#![total]`, `proved = True`, 0 axioms) between `base` (upstream linear scan / naive models) and `opt` (hinted binary search span resolver, zero-alloc keyword classifier, single-pass token-kind lookahead) and builds `libvim9jit_rattle.so` for direct Rust FFI parity & benchmark checks.
- **Upstream PR branches:** Clean native Rust backports (`rustc 1.72.0` compatible) with zero Rattle files, headers, or Bazel dependencies.

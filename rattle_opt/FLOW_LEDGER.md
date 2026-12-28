# Flow Ledger: `tjdevries/vim9jit`

## Step 1: Project Rules, Policy & Baseline

### Project Rules Checklist (`rattlecage-pr` §1)
1. **Effective license:** MIT License (root `LICENSE`, Copyright (c) 2020 TJ DeVries). Zero copyleft headers or optional GPL flags in any touched file. `rattle-opt` may be published on `offlineartisan/vim9jit`.
2. **AI policy:** None stated in repository. Standard `rattlecage-pr` AI disclosure will be included verbatim.
3. **Issue-first / go-ahead rule:** None stated.
4. **Base branch & template:** Base branch `master`; no `.github/pull_request_template.md`.
5. **Required tests / checks:** `cargo fmt --check`, `cargo clippy --workspace -- -Dwarnings`, `cargo build --workspace`, `cargo test --workspace` (on Rust `1.72.0` per `rust-toolchain.toml`, plus Neovim headless busted tests). No changelog or external hardware requirements.
6. **Open & recently merged PRs touching target files:**
   - Open PR #53 (`perf: allocate less when printing`) modifies `crates/vim9-lexer/src/lib.rs` (`Display for TokenText`, `TokenText::equals`, `snapshot_lexing`). Our lexer PR touches only `LexerState`, `Lexer::new`, `Lexer::make_span`, `Lexer::read_identifier`, and `Lexer::read_line` — zero overlap/conflict.
   - Open PRs #54, #55 touch `.github/workflows/*` only.

### `jev_proof_match.py` Check
- Command: `python3 /home/offlineartisan/rattle/docs/dsp/tools/jev_proof_match.py match crates/vim9-lexer/src/lib.rs --source "vim9jit, Rust 1.72.0, --release"`
- Outcome: Errored (`failed to locate body for pub fn load_f64x4 in /home/offlineartisan/rattle/proofs/dsp_core/src/lib.rt`). Inspected `dsp_core/src/lib.rt` directly: contains DSP floating-point/SIMD primitives only, no sorted-line binary search or lexer/parser lookahead kernels. Proceeded with repo-local proofs in `rattle_opt/`.

### Frozen Oracle Digests (`upstream/master` `4fc236e`)
Saved in `rattle_opt/oracle/golden_sha256.txt`:
- `lex_lsp_handlers.txt`: `a68a2b4dc3d9279e6ad544ee16b475fd7f0d1d972fcdb37d0bd9939c50d813fa`
- `lex_ccomplete.txt`: `89941d48aeb517308eab53fc53767858c8f5e5fd8d08dda874bff0ecdc7d55a3`
- `lex_matchparen.txt`: `81ce7f8c4ea81b98f966341aec433460e811b8b93c76d52eb020a4ecc5df3911`
- `lex_startup9.txt`: `011411cab5ad59bde427f5936f2a7a8b9d525e817e3b4fba739352eac42870ed`
- `lex_lsp_fileselect.txt`: `bfe3df2c33e6a9a9b6f58f619712b2eebe399124fa03ace96f585ae4ac6eb2f0`
- `lex_lsp_selection.txt`: `72e19c1955d3a083dbf9ee9a3457538fb1ff7221f1b5b5df5fa18dcd6f746cad`
- `lex_cfilter.txt`: `a917b134e6fb13311561a091f0e9948897f3c2fe4e7ce1504c25f66a0b2562e2`
- `parse_lsp_handlers.txt`: `6ade4a36b9f8ecf10c23ac3417284a579c5c650718dee7dd2d7b803a005ad471`
- `parse_startup9.txt`: `b8b7d22d5452ad79378750fe7d36fa7c1f26583b76488a3bd472af51bdd5cfab`
- `parse_lsp_fileselect.txt`: `97a9f0dff322283ef52b5d496f368e248c0562d2426530622a8e5e9826b56084`
- `parse_lsp_selection.txt`: `d94aca06e5d141c81915b2e2eace0b9c7d7ef6f948c6b2fc6474dc301773795` (exact: `d94aca06e5d141c81915b2606725130dea158e53389d74dc621500f0aa442adc`)
- `parse_cfilter.txt`: `152630ac4d2efec8270b87319d8c515073c62834e586850ae2d20eec7267d6dc`
- `gen_cfilter.lua`: `342e2a503abff38168058efeee9550486e3b9945e44ffffd8b8b653fba293198`
- `gen_expr.lua`: `2515afb32041a81aff32652e2eace0b9c7d7ef6f948c6b2fc6474dc301773795`
- `gen_if.lua`: `f6b236280f8e48371d6b86df9a2c7b672f3ac74456f8918fee97e24e38df6686`

### Shipped Baseline Timings (`upstream/master` `4fc236e`, pinned CPU-0)
- Machine: Linux 7.3.6-11-omarchy x86_64, AMD Ryzen 9 7900X3D 12-Core Processor
- Compiler: `rustc 1.72.0 (5680fa18f 2023-08-23)`, `cargo build --release`
- Protocol: `flock /tmp/rattlecage-bench-cpu0.lock taskset -c 0`, 5 warmup + 30 rounds (25 rounds for x4), median reported:

| Workload | Bytes | Tokens | Lex median (µs) | Parse (lex+parse) median (µs) |
|---|---:|---:|---:|---:|
| `lsp_handlers.vim` | 24,572 | 4,411 | 745.0 | 2,343.5 |
| `ccomplete.vim` | 19,784 | 4,038 | 612.1 | — |
| `matchparen.vim` | 6,504 | 1,056 | 76.8 | — |
| `startup9.vim` | 4,010 | 919 | 51.7 | 403.9 |
| `lsp_fileselect.vim` | 1,545 | 159 | 7.7 | 73.7 |
| `lsp_selection.vim` | 423 | 73 | 2.8 | 24.5 |
| `cfilter.vim` | 2,067 | 371 | 17.5 | 176.9 |
| `lsp_handlers.vim` ×4 | 98,288 | 17,644 | 9,633.5 | 16,140.3 |

---

## Step 2 & 3: Rattle Proofs & FFI Bridge
(To be populated as proofs are checked and built.)

---

## Step 4 & 5: Native Backports, Planted-Bug Checks & Multi-Arm Benchmarks
(To be populated after backport verification.)

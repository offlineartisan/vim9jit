# Flow Ledger: `tjdevries/vim9jit`

## Step 1: Project Rules, Policy & Baseline

### Project Rules Checklist (`rattlecage-pr` §1)
1. **Effective license:** MIT License (root `LICENSE`, Copyright (c) 2020 TJ DeVries). Zero copyleft headers or optional GPL flags in any touched file. `rattle-opt` may be published on `offlineartisan/vim9jit`.
2. **AI policy:** None stated in repository. Standard `rattlecage-pr` AI disclosure included verbatim in all PR descriptions.
3. **Issue-first / go-ahead rule:** None stated.
4. **Base branch & template:** Base branch `master`; no `.github/pull_request_template.md`.
5. **Required tests / checks:** `cargo fmt --check`, `cargo clippy --workspace -- -Dwarnings`, `cargo build --workspace`, `cargo test --workspace` (Rust `1.72.0` per `rust-toolchain.toml`, including `insta` snapshots and Neovim headless `plenary.nvim` busted tests). No changelog or external hardware requirements.
6. **Open & recently merged PRs touching target files:**
   - Open PR #53 (`perf: allocate less when printing`) modifies `crates/vim9-lexer/src/lib.rs` (`Display for TokenText`, `TokenText::equals`, `snapshot_lexing`). Verified via `git apply --check` that PR #53 applies cleanly with zero conflicts on top of our `perf/lexer-span-lookup` branch.
   - Open PRs #54, #55 touch `.github/workflows/*` only.

### `jev_proof_match.py` Check
- Command: `python3 /home/offlineartisan/rattle/docs/dsp/tools/jev_proof_match.py match crates/vim9-lexer/src/lib.rs --source "vim9jit, Rust 1.72.0, --release"`
- Outcome: Errored (`failed to locate body for pub fn load_f64x4 in /home/offlineartisan/rattle/proofs/dsp_core/src/lib.rt`). Inspected `dsp_core/src/lib.rt` directly: DSP floating-point/SIMD primitives only; no sorted-line binary search or lexer/parser lookahead kernels. Ran `dup_scan.py --min 2 --extra rattle_opt`: zero duplicates with `dsp_core`.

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
- `parse_lsp_selection.txt`: `d94aca06e5d141c81915b2606725130dea158e53389d74dc621500f0aa442adc`
- `parse_cfilter.txt`: `152630ac4d2efec8270b87319d8c515073c62834e586850ae2d20eec7267d6dc`
- `gen_cfilter.lua`: `342e2a503abff38168058efeee9550486e3b9945e44ffffd8b8b653fba293198`
- `gen_expr.lua`: `2515afb32041a81aff32652e2eace0b9c7d7ef6f948c6b2fc6474dc301773795`
- `gen_if.lua`: `f6b236280f8e48371d6b86df9a2c7b672f3ac74456f8918fee97e24e38df6686`

---

## Step 2 & 3: Proved Rattle Kernels & Direct Rust FFI Bridge

### Proved Crates (`#![total]`, `proved = True`, 0 axioms, 0 `unproved`)
- `//base:vim9jit_base` + `//base:vim9jit_base_test`: PASSED (0 axioms)
  - `find_first_gt_linear`, `make_span_base`, `classify_keyword_base`, `line_flags_base`, `peek_info_base`
- `//opt:vim9jit_opt` + `//opt:vim9jit_opt_test`: PASSED (0 axioms)
  - `find_first_gt_opt` (hinted O(1) current/next-row check + O(log L) binary search, proved equivalent to `is_first_gt` for all strictly increasing `lines` and arbitrary `hint`)
  - `make_span_opt` (O(1) hinted `start_row` + O(1) same-line `end_row` fast path + O(log L) fallback, proved to satisfy `is_span_result`, with `first_gt_unique` and `span_result_unique` uniqueness theorems in `opt/proofs/Lib.antt`)
  - `classify_keyword_opt` (length-switched zero-alloc char-slice match, proved `result ≡ kw_spec chars.now`)
  - `line_flags_opt` (single-pass line scanner replacing 3 separate line scans, proved `result ≡ line_flags_spec kinds.now`)
  - `peek_info_opt` (O(1) non-whitespace/non-comment fast path + single-pass token-kind lookahead, proved to satisfy `is_peek_info_result`)
- `//:vim9jit_bridge` + `//:libvim9jit_rattle.so`: BUILT cleanly; 8 exported C ABI symbols; 0 `ud2` instructions inside any exported kernel (only 2 `ud2` in runtime `_overflow`/`_panic` stubs).

### Rattle Planted-Bug Checks (`rattle_opt/opt/src/lib.rt`)
1. Off-by-one in `find_first_gt_opt` (`return hint + 1;` -> `return hint;`): **CAUGHT (Bazel build failed)**
2. Wrong keyword id in `classify_keyword_opt` (`return 3;` -> `return 1;` for `"null"`): **CAUGHT (Bazel build failed)**
3. Corrupted `MethodArrow` tag in `line_flags_opt` (`k == 3` -> `k == 9`): **CAUGHT (Bazel build failed)**

### Direct Rust FFI Parity & Microbenchmark (`rattle_opt/rust_harness`)
- Parity vs independent reference and between `rattle-base` and `rattle-opt`:
  - `span_checks=17,560` (each checked with sequential hint + 4 adversarial/stale/out-of-bounds hints = 87,800 checks) + `start > end` rejection: **0 mismatches**
  - `kw_checks=27` (all 6 keywords + near-misses + non-ASCII): **0 mismatches**
  - `line_flags_checks=2,801` (exhaustive sequences length 0..=4): **0 mismatches**
  - `peek_info_checks=3,900` (exhaustive sequences length 2..=5): **0 mismatches**
- Pinned CPU-0 interleaved FFI microbenchmark (`lsp_handlers.vim`, 4,410 spans, 777 lines, 30 rounds after 5 warmup):
  - `vim9jit_rattle_make_span_base`: **336.58 µs**
  - `vim9jit_rattle_make_span_opt`: **49.62 µs** (**6.78× speedup**)

---

## Step 4 & 5: Native Backports, Planted-Bug Checks & Multi-Arm Benchmarks

### Optimization Triage
- **Bucket A (Backported to native Rust):**
  - PR 1 (`perf/lexer-span-lookup`, commit `705230d`): `LexerState::last_row` cursor hint + `find_row_hinted` (O(1) current/next row + `partition_point` O(log L)), O(1) same-line `end_row` fast path, single-pass `Lexer::new`, zero-alloc `&[char]` keyword matching (`classify_keyword`), `TokenText::Slice` for single-char tokens and separator-free integers, `String::push` in `read_line`.
  - PR 2 (`perf/parser-zero-alloc-lookahead`, commit `3c54101`): `fn` pointers for `PrefixFn`/`InfixFn` (replacing `Box<dyn Fn>`), zero-alloc `peek_nkind`, `TokenKind`-only `PeekInfo` with O(1) fast path and single lookup in `parse_expression`, single-pass `scan_line_flags` in `parse_command` and `CallCommand::matches`, zero-alloc `front_text_eq` / stack-buffered `front_text_ascii` command dispatch, static `IF_ENDINGS`/`TRY_ENDINGS` slices replacing per-command `HashSet<String>`.
- **Bucket B (Rattle-only):** Formal totality and functional equivalence proofs under `#![total]`.

### Native Planted-Bug Checks
- **`perf/lexer-span-lookup` (`cargo test -p vim9-lexer`, 18 tests):**
  1. `find_row_hinted` fast-path 1 off-by-one (`Some(hint)` -> `Some(hint + 1)`): **CAUGHT (RED)**
  2. `find_row_hinted` fast-path 2 wrong row (`Some(next_idx)` -> `Some(hint)`): **CAUGHT (RED)**
  3. `find_row_hinted` binary search off-by-one (`Some(idx - 1)` -> `Some(idx)`): **CAUGHT (RED)**
  4. `make_span` same-line guard `<` -> `<=`: initially survived; added exact boundary test `make_span(0, 4)`, then **CAUGHT (RED)**
  5. `classify_keyword` `"null"` arm -> `Keyword::None`: **CAUGHT (RED)**
  6. `read_number` `slice.contains(&'\'')` -> `false`: **CAUGHT (RED)**
- **`perf/parser-zero-alloc-lookahead` (`cargo test -p vim9-parser`, 38 tests):**
  1. `peek_info` fast-path guard -> `true`: **CAUGHT (RED)**
  2. `peek_info` `skipped_ws: ws_idx > 1` -> `false`: **CAUGHT (RED)**
  3. `scan_line_flags` `MethodArrow` branch -> `false`: **CAUGHT (RED)**
  4. `front_text_ascii` length guard `> buf.len()` -> `>= 4`: **CAUGHT (RED)**
  5. `IF_ENDINGS` dropping `"elseif"`: **CAUGHT (RED)**

### Combined Series Validation (`BACKPORT.md` §5)
- Merged `perf/lexer-span-lookup` (`705230d`) and `perf/parser-zero-alloc-lookahead` (`3c54101`) onto `upstream/master` (`4fc236e`) with zero conflicts.
- `cargo fmt --check`, `cargo clippy --workspace -- -Dwarnings`, `cargo test --workspace` (27 gen + 18 lexer + 38 parser = 83 tests): all PASSED.
- All 15 golden SHA-256 oracle digests matched bit-for-bit (`SERIES_ORACLE_EXACT_MATCH`).

### Interleaved Pinned CPU-0 Multi-Arm Benchmarks
- Machine: Linux 7.3.6-11-omarchy x86_64, AMD Ryzen 9 7900X3D 12-Core Processor
- Compiler: `rustc 1.72.0 (5680fa18f 2023-08-23)`, `cargo build --release`
- Protocol: `flock /tmp/rattlecage-bench-cpu0.lock taskset -c 0`, 5 interleaved passes × (5 warmup + 30 measured rounds) = 150 measured rounds per arm; median of pass medians reported.
- Cross-target note: ARM64/macOS and Windows were **not tested** (linked remote Mac unreachable).

#### Lexer (`Lexer::new` + `next_token` loop to `EndOfFile`)
| Workload | Bytes | Tokens | Upstream (µs) | `perf/lexer-span-lookup` (µs) | Speedup |
|---|---:|---:|---:|---:|---:|
| `lsp_selection.vim` | 423 | 73 | 2.8 | 1.8 | 1.56× |
| `lsp_fileselect.vim` | 1,545 | 159 | 7.8 | 4.3 | 1.81× |
| `cfilter.vim` | 2,067 | 371 | 17.6 | 8.7 | 2.02× |
| `startup9.vim` | 4,010 | 919 | 51.8 | 19.3 | 2.68× |
| `matchparen.vim` | 6,504 | 1,056 | 76.8 | 24.8 | 3.10× |
| `ccomplete.vim` | 19,784 | 4,038 | 611.4 | 89.7 | 6.82× |
| `lsp_handlers.vim` | 24,572 | 4,411 | 747.5 | 103.8 | 7.20× |
| `lsp_handlers.vim` ×4 | 98,288 | 17,644 | 9,603.9 | 402.8 | 23.84× |

#### Parser (`Lexer::new` + `Parser::new` + `parse_program`)
| Workload | Bytes | Upstream (µs) | `perf/lexer` (µs) | `perf/parser` (µs) | `perf/parser` Speedup | Combined (µs) | Combined Speedup |
|---|---:|---:|---:|---:|---:|---:|---:|
| `lsp_selection.vim` | 423 | 24.2 | 23.7 | 11.1 | 2.18× | 10.3 | 2.35× |
| `lsp_fileselect.vim` | 1,545 | 72.4 | 70.9 | 26.2 | 2.76× | 23.0 | 3.15× |
| `cfilter.vim` | 2,067 | 176.0 | 168.6 | 68.2 | 2.58× | 57.5 | 3.06× |
| `startup9.vim` | 4,010 | 402.2 | 373.3 | 188.2 | 2.14× | 149.9 | 2.68× |
| `lsp_handlers.vim` | 24,572 | 2,329.9 | 1,744.5 | 1,391.2 | 1.67× | 752.4 | 3.10× |
| `lsp_handlers.vim` ×4 | 98,288 | 15,945.0 | 6,935.3 | 12,130.9 | 1.31× | 2,955.6 | 5.39× |

### Complete Cost (`size target/release/vim9jit`)
| Arm | `.text` (B) | `.data` (B) | `.bss` (B) | Total (B) | Diff lines |
|---|---:|---:|---:|---:|---|
| `upstream/master` (`4fc236e`) | 5,119,747 | 302,856 | 5,976 | 5,428,579 | baseline |
| `perf/lexer-span-lookup` (`705230d`) | 5,119,675 (-72) | 303,024 | 5,872 | 5,428,571 (-8) | +211 / -68 (1 file, incl. unit tests) |
| `perf/parser-zero-alloc-lookahead` (`3c54101`) | 5,094,599 (-25,148) | 302,984 | 2,328 | 5,399,911 (-28,668) | +302 / -189 (3 files, incl. unit tests) |
| Combined (`series-check`) | 5,093,451 (-26,296) | 303,152 | 3,296 | 5,399,899 (-28,680) | +513 / -257 (4 files) |

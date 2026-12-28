use std::fs;
use std::path::Path;
use std::time::Instant;
use vim9_lexer::{snapshot_lexing, Lexer, TokenKind};
use vim9_parser::Parser;

extern "C" {
    fn vim9jit_rattle_make_span_base(
        lines_ptr: *const u64,
        lines_len: usize,
        start: u64,
        end: u64,
        out: *mut u64,
    ) -> u32;

    fn vim9jit_rattle_make_span_opt(
        lines_ptr: *const u64,
        lines_len: usize,
        start: u64,
        end: u64,
        hint: usize,
        out: *mut u64,
    ) -> u32;

    fn vim9jit_rattle_classify_keyword_base(chars_ptr: *const u32, chars_len: usize) -> u32;
    fn vim9jit_rattle_classify_keyword_opt(chars_ptr: *const u32, chars_len: usize) -> u32;

    fn vim9jit_rattle_line_flags_base(kinds_ptr: *const u8, kinds_len: usize) -> u8;
    fn vim9jit_rattle_line_flags_opt(kinds_ptr: *const u8, kinds_len: usize) -> u8;

    fn vim9jit_rattle_peek_info_base(kinds_ptr: *const u8, kinds_len: usize, out: *mut u8);
    fn vim9jit_rattle_peek_info_opt(kinds_ptr: *const u8, kinds_len: usize, out: *mut u8);
}

fn independent_make_span(lines: &[u64], start: u64, end: u64) -> Option<[u64; 4]> {
    if start > end {
        return None;
    }
    let ks = lines.iter().position(|&v| v > start)?;
    if ks == 0 {
        return None;
    }
    let sr = ks - 1;
    let ke = lines.iter().position(|&v| v > end)?;
    if ke == 0 {
        return None;
    }
    let er = ke - 1;
    Some([sr as u64, start - lines[sr], er as u64, end - lines[er]])
}

fn independent_classify_kw(s: &str) -> u32 {
    match s {
        "true" => 1,
        "false" => 2,
        "null" => 3,
        "is" => 4,
        "isnot" => 5,
        "normal" => 6,
        _ => 0,
    }
}

fn independent_line_flags(kinds: &[u8]) -> u8 {
    let mut lp = 0u8;
    let mut asgn = 0u8;
    let mut arr = 0u8;
    for &k in kinds {
        if k == 0 || k == 1 {
            break;
        }
        if k == 4 {
            lp = 1;
        }
        if k == 5 {
            asgn = 2;
        }
        if k == 3 {
            arr = 4;
        }
    }
    lp + asgn + arr
}

fn independent_peek_info(kinds: &[u8]) -> [u8; 4] {
    let next = kinds[1];
    let i_ws = (1..kinds.len())
        .find(|&i| kinds[i] != 1)
        .unwrap_or(kinds.len());
    let i_cm = (1..kinds.len())
        .find(|&i| kinds[i] != 1 && kinds[i] != 2)
        .unwrap_or(kinds.len());
    let post_ws = if i_ws < kinds.len() { kinds[i_ws] } else { 0 };
    let post_cm = if i_cm < kinds.len() { kinds[i_cm] } else { 0 };
    let skipped = if post_cm == 3 {
        u8::from(i_cm > 1)
    } else {
        u8::from(i_ws > 1)
    };
    [next, post_ws, post_cm, skipped]
}

fn build_line_table(src: &str) -> Vec<u64> {
    let mut lines = vec![0u64];
    for (idx, ch) in src.chars().enumerate() {
        if ch == '\n' {
            lines.push((idx + 1) as u64);
        }
    }
    lines
}

fn bench_median_us<F: FnMut()>(rounds: usize, mut f: F) -> f64 {
    for _ in 0..5 {
        f();
    }
    let mut times = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        let t0 = Instant::now();
        f();
        times.push(t0.elapsed().as_nanos() as f64 / 1000.0);
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    times[times.len() / 2]
}

fn verify_ffi_parity(repo_root: &Path) {
    // 1. Span parity on real lsp_handlers.vim line table + adversarial queries & hints
    let lsp_src = fs::read_to_string(repo_root.join("crates/shared/snapshots/lsp_handlers.vim")).unwrap();
    let lines = build_line_table(&lsp_src);
    let max_off = *lines.last().unwrap() + 10;

    let mut span_checks = 0usize;
    let mut hint = 0usize;
    for start in (0..=max_off).step_by(7) {
        for delta in [0u64, 1, 5, 30, 120] {
            let end = start + delta;
            let mut ob = [0u64; 4];
            let mut oo = [0u64; 4];
            let okb = unsafe {
                vim9jit_rattle_make_span_base(lines.as_ptr(), lines.len(), start, end, ob.as_mut_ptr())
            };
            let oko = unsafe {
                vim9jit_rattle_make_span_opt(lines.as_ptr(), lines.len(), start, end, hint, oo.as_mut_ptr())
            };
            let ref_span = independent_make_span(&lines, start, end);
            assert_eq!(okb, oko, "ok mismatch at start={start} end={end} hint={hint}");
            assert_eq!(okb == 1, ref_span.is_some());
            if okb == 1 {
                assert_eq!(ob, oo);
                assert_eq!(ob, ref_span.unwrap());
                hint = oo[0] as usize;
            }
            // Also check stale / out-of-bounds hints
            for bad_hint in [0usize, lines.len() / 2, lines.len(), usize::MAX] {
                let mut oo2 = [0u64; 4];
                let oko2 = unsafe {
                    vim9jit_rattle_make_span_opt(lines.as_ptr(), lines.len(), start, end, bad_hint, oo2.as_mut_ptr())
                };
                assert_eq!(okb, oko2);
                if okb == 1 {
                    assert_eq!(ob, oo2);
                }
            }
            span_checks += 1;
        }
    }
    // Check start > end rejection
    let mut ob = [0u64; 4];
    let mut oo = [0u64; 4];
    assert_eq!(unsafe { vim9jit_rattle_make_span_base(lines.as_ptr(), lines.len(), 20, 10, ob.as_mut_ptr()) }, 0);
    assert_eq!(unsafe { vim9jit_rattle_make_span_opt(lines.as_ptr(), lines.len(), 20, 10, 0, oo.as_mut_ptr()) }, 0);

    // 2. Keyword classification parity
    let words = [
        "", "i", "is", "it", "isn", "isno", "isnot", "isnot_", "tru", "true", "truee",
        "fals", "false", "false1", "nul", "null", "nullx", "norma", "normal", "normally",
        "True", "FALSE", "var", "def", "enddef", "vim9script", "日本語",
    ];
    for w in words {
        let u32s: Vec<u32> = w.chars().map(|c| c as u32).collect();
        let rb = unsafe { vim9jit_rattle_classify_keyword_base(u32s.as_ptr(), u32s.len()) };
        let ro = unsafe { vim9jit_rattle_classify_keyword_opt(u32s.as_ptr(), u32s.len()) };
        let rr = independent_classify_kw(w);
        assert_eq!(rb, ro, "kw mismatch for {w:?}");
        assert_eq!(rb, rr, "kw ref mismatch for {w:?}");
    }

    // 3. Line flags parity (exhaustive over all short sequences of length <= 5)
    let mut lf_checks = 0usize;
    let alphabet = [0u8, 1, 2, 3, 4, 5, 6];
    let mut seq = Vec::new();
    for len in 0..=4 {
        let total = alphabet.len().pow(len as u32);
        for mut code in 0..total {
            seq.clear();
            for _ in 0..len {
                seq.push(alphabet[code % alphabet.len()]);
                code /= alphabet.len();
            }
            let rb = unsafe { vim9jit_rattle_line_flags_base(seq.as_ptr(), seq.len()) };
            let ro = unsafe { vim9jit_rattle_line_flags_opt(seq.as_ptr(), seq.len()) };
            let rr = independent_line_flags(&seq);
            assert_eq!(rb, ro, "line_flags mismatch on {seq:?}");
            assert_eq!(rb, rr, "line_flags ref mismatch on {seq:?}");
            lf_checks += 1;
        }
    }

    // 4. Peek info parity (exhaustive over all sequences of length 2..=5)
    let mut pi_checks = 0usize;
    let pk_alpha = [0u8, 1, 2, 3, 6];
    for len in 2..=5 {
        let total = pk_alpha.len().pow(len as u32);
        for mut code in 0..total {
            seq.clear();
            for _ in 0..len {
                seq.push(pk_alpha[code % pk_alpha.len()]);
                code /= pk_alpha.len();
            }
            let mut ob = [0u8; 4];
            let mut oo = [0u8; 4];
            unsafe {
                vim9jit_rattle_peek_info_base(seq.as_ptr(), seq.len(), ob.as_mut_ptr());
                vim9jit_rattle_peek_info_opt(seq.as_ptr(), seq.len(), oo.as_mut_ptr());
            }
            let rr = independent_peek_info(&seq);
            assert_eq!(ob, oo, "peek_info mismatch on {seq:?}");
            assert_eq!(ob, rr, "peek_info ref mismatch on {seq:?}");
            pi_checks += 1;
        }
    }

    println!(
        "FFI_PARITY_PASS: span_checks={} (x5 hints) kw_checks={} line_flags_checks={} peek_info_checks={}",
        span_checks, words.len(), lf_checks, pi_checks
    );
}

fn bench_ffi(repo_root: &Path) {
    let lsp_src = fs::read_to_string(repo_root.join("crates/shared/snapshots/lsp_handlers.vim")).unwrap();
    let lines = build_line_table(&lsp_src);
    // Build realistic sequential token offsets from lsp_handlers.vim
    let mut queries: Vec<(u64, u64)> = Vec::new();
    let lexer = Lexer::new(&lsp_src);
    while let Ok(tok) = lexer.next_token() {
        if tok.kind == TokenKind::EndOfFile {
            break;
        }
        let s = lines[tok.span.start_row] + tok.span.start_col as u64;
        let e = lines[tok.span.end_row] + tok.span.end_col as u64;
        queries.push((s, e));
    }

    // Interleaved 30-round FFI benchmark for make_span_base vs make_span_opt
    let mut base_times = Vec::with_capacity(30);
    let mut opt_times = Vec::with_capacity(30);
    for round in 0..35 {
        let mut sink_b = 0u64;
        let t0 = Instant::now();
        let mut out = [0u64; 4];
        for &(s, e) in &queries {
            unsafe { vim9jit_rattle_make_span_base(lines.as_ptr(), lines.len(), s, e, out.as_mut_ptr()) };
            sink_b = sink_b.wrapping_add(out[0] ^ out[1]);
        }
        let db = t0.elapsed().as_nanos() as f64 / 1000.0;
        std::hint::black_box(sink_b);

        let mut sink_o = 0u64;
        let t1 = Instant::now();
        let mut hint = 0usize;
        for &(s, e) in &queries {
            unsafe { vim9jit_rattle_make_span_opt(lines.as_ptr(), lines.len(), s, e, hint, out.as_mut_ptr()) };
            hint = out[0] as usize;
            sink_o = sink_o.wrapping_add(out[0] ^ out[1]);
        }
        let do_ = t1.elapsed().as_nanos() as f64 / 1000.0;
        std::hint::black_box(sink_o);

        if round >= 5 {
            base_times.push(db);
            opt_times.push(do_);
        }
    }
    base_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    opt_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mb = base_times[base_times.len() / 2];
    let mo = opt_times[opt_times.len() / 2];
    println!(
        "FFI_BENCH make_span (lsp_handlers.vim, {} spans, {} lines): rattle-base={:.2}us rattle-opt={:.2}us speedup={:.2}x",
        queries.len(), lines.len(), mb, mo, mb / mo
    );

    // Live crate benchmarks
    let lex_us = bench_median_us(30, || {
        let l = Lexer::new(&lsp_src);
        while let Ok(t) = l.next_token() {
            if t.kind == TokenKind::EndOfFile {
                break;
            }
        }
    });
    let parse_us = bench_median_us(30, || {
        let l = Lexer::new(&lsp_src);
        let p = Parser::new(&l);
        std::hint::black_box(p.parse_program());
    });
    println!(
        "CRATE_BENCH lsp_handlers.vim: lex={:.1}us parse={:.1}us",
        lex_us, parse_us
    );
    // Keep snapshot_lexing referenced so oracle check can run if requested
    let _ = snapshot_lexing("vim9script\n");
}

fn main() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    verify_ffi_parity(repo_root);
    bench_ffi(repo_root);
}

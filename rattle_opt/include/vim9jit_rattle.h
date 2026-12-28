#ifndef VIM9JIT_RATTLE_H
#define VIM9JIT_RATTLE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Preconditions:
 * - lines_ptr != NULL, lines_len >= 1
 * - lines_ptr[0] == 0 and lines_ptr is strictly increasing
 * - out != NULL (writable buffer of 4 uint64_t: [start_row, start_col, end_row, end_col])
 * Returns 1 on valid span, 0 on error (start > end or offset out of line table).
 */
uint32_t vim9jit_rattle_make_span_base(
    const uint64_t *lines_ptr,
    size_t lines_len,
    uint64_t start,
    uint64_t end,
    uint64_t out[4]
);

/*
 * Same preconditions as vim9jit_rattle_make_span_base; hint may be any size_t.
 */
uint32_t vim9jit_rattle_make_span_opt(
    const uint64_t *lines_ptr,
    size_t lines_len,
    uint64_t start,
    uint64_t end,
    size_t hint,
    uint64_t out[4]
);

/*
 * Preconditions: chars_ptr non-NULL when chars_len > 0 (Unicode scalar values).
 * Returns keyword id: 1=true, 2=false, 3=null, 4=is, 5=isnot, 6=normal, 0=other.
 */
uint32_t vim9jit_rattle_classify_keyword_base(const uint32_t *chars_ptr, size_t chars_len);
uint32_t vim9jit_rattle_classify_keyword_opt(const uint32_t *chars_ptr, size_t chars_len);

/*
 * Preconditions: kinds_ptr non-NULL when kinds_len > 0.
 * Tags: 0=Eof, 1=Eol, 2=Comment, 3=MethodArrow, 4=LeftParen, 5=Assignment, >=6=Other.
 * Returns bitmask: bit0=has_lparen, bit1=has_assign, bit2=has_method_arrow.
 */
uint8_t vim9jit_rattle_line_flags_base(const uint8_t *kinds_ptr, size_t kinds_len);
uint8_t vim9jit_rattle_line_flags_opt(const uint8_t *kinds_ptr, size_t kinds_len);

/*
 * Preconditions: kinds_ptr != NULL, kinds_len >= 2, out != NULL (writable 4 bytes).
 * Writes [next_kind, post_ws_kind, post_comment_kind, skipped (0 or 1)].
 */
void vim9jit_rattle_peek_info_base(const uint8_t *kinds_ptr, size_t kinds_len, uint8_t out[4]);
void vim9jit_rattle_peek_info_opt(const uint8_t *kinds_ptr, size_t kinds_len, uint8_t out[4]);

#ifdef __cplusplus
}
#endif

#endif /* VIM9JIT_RATTLE_H */

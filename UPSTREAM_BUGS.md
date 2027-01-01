# Bugs found in upstream fast_matrix_market

- Format: 1
- Upstream: fast_matrix_market 1.7.7, commit b6172c96ef73d16b2c10917373bacec1a7583a31
- Audited: 2026-12-30, unknown rounds
- Not covered: unknown

Bugs found in the original C++ `fast_matrix_market` while hardening this translation.
Checked 2026-12-30 against commit `b6172c96ef73`, which was then the latest upstream commit.
None of them are present in this translation ("here"). Differences that are not due to bugs are in [DEVIATIONS.md](DEVIATIONS.md).

Entries with evidence `sanitizer` were reproduced with Apple clang 21, AddressSanitizer and UBSan,
without the optional `fast_float`, Dragonbox and Ryu dependencies; those with `read` only by reading.
Inputs omit the `%%MatrixMarket` banner prefix; `/` separates lines. Locations are in `include/fast_matrix_market/`.

## Out-of-bounds memory access from file contents

### FMM-B001: `nrows * ncols` overflows
- Type: integer (CWE-190)
- Effect: memory-write
- Trigger: malformed-file
- Input: user
- Severity: high
- Security: possible
- Evidence: sanitizer
- Location: app/array.hpp:56; header.hpp:84,255
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

Input: `matrix coordinate real general / 4294967296 4294967296 1 / 1 1 7`, read into an array. The product overflows to
0, so the output is empty and the value is written outside of it.

For the same reason, an array file of 4294967296 x 4294967296 with no values is accepted, because its element count overflows to 0.

Here, sizes that overflow or cannot be allocated are errors.

### FMM-B002: Array files with zero rows can contain values
- Type: memory (CWE-787)
- Effect: memory-write
- Trigger: malformed-file
- Input: user
- Severity: high
- Security: possible
- Evidence: sanitizer
- Location: read_body.hpp:358-389, read_chunk_array
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

Input: `matrix array real general / 0 5 / 1`, read into an array. `row == nrows` never holds when `nrows` is 0, so values are accepted.

### FMM-B003: One value too many is accepted in skew-symmetric array files
- Type: memory (CWE-787)
- Effect: memory-write
- Trigger: malformed-file
- Input: user
- Severity: high
- Security: possible
- Evidence: sanitizer
- Location: read_body.hpp:384-386, read_chunk_array
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

Input: `matrix array real skew-symmetric / 2 2 / 1 / 2`, read as triplets. The extra value is taken as a final diagonal element.

### FMM-B004: The only row of a 1 x 1 skew-symmetric array file is skipped
- Type: memory (CWE-787)
- Effect: memory-write
- Trigger: malformed-file
- Input: user
- Severity: high
- Security: possible
- Evidence: sanitizer
- Location: read_body.hpp:339-347, read_chunk_array
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

Input: `matrix array real skew-symmetric / 1 1 / 1`, read as triplets. After the row is skipped, `row == nrows` never holds.

### FMM-B005: Symmetric matrices are not required to be square
- Type: memory (CWE-787)
- Effect: memory-write
- Trigger: malformed-file
- Input: user
- Severity: high
- Security: possible
- Evidence: sanitizer
- Location: read_body.hpp:126-187,331-399
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

- `matrix array real symmetric / 2 3 / 1 / 2 / 3 / 4 / 5`, read as triplets, accesses memory out of bounds.
- `matrix coordinate real symmetric / 5 1 1 / 5 1 1`, read into a column-major array, does too: the mirrored element is
  outside the matrix.
- Non-square symmetric matrices give out-of-range indices in triplet reads, even where memory access stays in bounds.

Here, matrices with symmetry must be square.

## Other problems when reading

### FMM-B006: A threaded read of an array with zero rows divides by zero
- Type: validation (CWE-369)
- Effect: crash
- Trigger: rare-valid-input
- Input: user
- Severity: medium
- Security: no
- Evidence: sanitizer
- Location: read_body_threads.hpp:121-122
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

### FMM-B007: Truncated symmetric array files are accepted
- Type: validation
- Effect: wrong-result
- Trigger: malformed-file
- Input: user
- Severity: medium
- Security: no
- Evidence: sanitizer
- Location: read_body.hpp:509-515
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

The missing elements become zeros at (0, 0). Here, array files with symmetry must contain the whole triangle.

### FMM-B008: Trailing junk in a value is ignored
- Type: validation
- Effect: wrong-result
- Trigger: malformed-file
- Input: user
- Severity: medium
- Security: no
- Evidence: sanitizer
- Location: read_body.hpp:239; field_conv.hpp:48-61
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

`1.5abc` reads as 1.5. Here, values must be entirely numeric. Extra fields after the value are still ignored, as upstream.

### FMM-B009: A missing value is taken from the next line with the `strtod` fallback
- Type: logic
- Effect: wrong-result
- Trigger: malformed-file
- Input: user
- Severity: medium
- Security: no
- Evidence: sanitizer
- Location: field_conv.hpp:196-231
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

`1 1 / 7` reads as element (1, 1) = 7. Here, a missing value is always an error.

### FMM-B010: `dense_2d_call_adding_parse_handler` adds the existing value twice
- Type: logic
- Effect: wrong-result
- Trigger: rare-valid-input
- Input: user
- Severity: medium
- Security: no
- Evidence: sanitizer
- Location: parse_handlers.hpp:231-233
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

Duplicates 1 and 2 sum to 4.

### FMM-B011: A negative `num_threads` converts to a huge unsigned thread count
- Type: integer (CWE-195)
- Effect: resource-exhaustion
- Trigger: invalid-option
- Input: option
- Severity: low
- Security: no
- Evidence: read
- Location: read_body_threads.hpp:61; write_body_threads.hpp:37
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

Here it means all cores. Large values are capped at four times the core count, or 64 if greater.

## Problems when writing

### FMM-B012: The default precision writes six decimals without Dragonbox
- Type: numeric
- Effect: wrong-result
- Trigger: rare-valid-input
- Input: user
- Severity: medium
- Security: no
- Evidence: sanitizer
- Location: field_conv.hpp:404-421, value_to_string_fallback
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

`1e-10` becomes `0.000000`. This needs a build without Dragonbox or floating-point `std::to_chars`.

### FMM-B013: `chunk_size_values = 0` loops forever
- Type: validation (CWE-835)
- Effect: hang
- Trigger: invalid-option
- Input: option
- Severity: low
- Security: no
- Evidence: sanitizer
- Location: formatters.hpp:172
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

Here, writer chunk sizes below 1 act as 1, and negative read chunk sizes as 0.

### FMM-B014: Writing a CSC/CSR matrix with no elements converts infinity to an integer
- Type: numeric
- Effect: none
- Trigger: rare-valid-input
- Input: user
- Severity: low
- Security: no
- Evidence: sanitizer
- Location: formatters.hpp:216-218,283, csc_formatter::next_chunk
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

This is undefined behavior.

### FMM-B015: CSC/CSR pointers are not validated
- Type: memory (CWE-125)
- Effect: memory-read
- Trigger: api
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: formatters.hpp:245-268
- Upstream: found in b6172c96ef73; latest checked: b6172c96ef73 (2026-12-30); reported: unknown
- Port: fixed

Inconsistent ones read out of bounds. Here, writers reject CSC/CSR pointers that do not match the matrix dimensions and
index count.

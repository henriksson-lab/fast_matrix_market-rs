# Upstream bugs

Bugs found in the original C++ `fast_matrix_market` while hardening this translation.
Checked 2026-12-30 against commit `b6172c96ef73`, which was then the latest upstream commit.
None of them are present in this translation.

Unless marked "by reading", each was reproduced with Apple clang 21, AddressSanitizer and UBSan,
without the optional `fast_float`, Dragonbox and Ryu dependencies.
Inputs omit the `%%MatrixMarket` banner prefix; `/` separates lines.

## Out-of-bounds memory access from file contents

| Input | Reader | Cause |
| --- | --- | --- |
| `matrix coordinate real general / 4294967296 4294967296 1 / 1 1 7` | array | `nrows * ncols` overflows to 0, so the output is empty (`app/array.hpp`, also `header.hpp`) |
| `matrix array real general / 0 5 / 1` | array | `row == nrows` never holds when `nrows` is 0, so values are accepted (`read_chunk_array`) |
| `matrix array real skew-symmetric / 2 2 / 1 / 2` | triplet | One value too many is accepted, as a final diagonal element (`read_chunk_array`) |
| `matrix array real skew-symmetric / 1 1 / 1` | triplet | The only row is skipped, then `row == nrows` never holds (`read_chunk_array`) |
| `matrix array real symmetric / 2 3 / 1 / 2 / 3 / 4 / 5` | triplet | Symmetric matrices are not required to be square |
| `matrix coordinate real symmetric / 5 1 1 / 5 1 1` | array, column-major | As above: the mirrored element is outside the matrix |

## Other problems when reading

* Non-square symmetric matrices give out-of-range indices in triplet reads, even where memory access stays in bounds.
* A threaded read of an array with zero rows divides by zero (`read_body_threads.hpp`).
* Truncated symmetric array files are accepted. The missing elements become zeros at (0, 0).
* An array file of 4294967296 x 4294967296 with no values is accepted, because its element count overflows to 0.
* Trailing junk in a value is ignored: `1.5abc` reads as 1.5.
* With the `strtod` fallback, a missing value is taken from the next line: `1 1 / 7` reads as element (1, 1) = 7.
* `dense_2d_call_adding_parse_handler` adds the existing value twice, so duplicates 1 and 2 sum to 4.
* A negative `num_threads` converts to a huge unsigned thread count (by reading).

## Problems when writing

* Without Dragonbox or floating-point `std::to_chars`, the default precision writes six decimals, so `1e-10` becomes `0.000000`.
* `chunk_size_values = 0` loops forever.
* Writing a CSC/CSR matrix with no elements converts infinity to an integer, which is undefined behavior (`csc_formatter::next_chunk`).
* CSC/CSR pointers are not validated, so inconsistent ones read out of bounds (by reading).

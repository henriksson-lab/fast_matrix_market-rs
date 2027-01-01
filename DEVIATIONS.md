# Deviations from upstream fast_matrix_market

- Format: 1
- Upstream: fast_matrix_market 1.7.7, commit b6172c96ef73d16b2c10917373bacec1a7583a31
- Audited: 2026-12-30, unknown rounds
- Not covered: unknown

Known behavior differences from the original C++ `fast_matrix_market` at commit `b6172c96ef73`.
See also [UPSTREAM_BUGS.md](UPSTREAM_BUGS.md), whose bugs are all avoided here.

## Stricter than upstream

The first ones are rules of the Matrix Market standard ([NISTIR 5935](https://math.nist.gov/MatrixMarket/reports/MMformat.ps)) that upstream does not check. Readers and writers both enforce them.

### FMM-D001: Coordinate files with symmetry may only list one triangle
- Reason: safety
- Output: content
- Upstream: accepts any entry
- Here: an error for entries above the diagonal, and for skew-symmetric ones also on it

Upstream's own `matrix_coordinate_real_skew-symmetric.mtx` test file breaks this rule and is rejected.

### FMM-D002: Hermitian matrices must be complex, and pattern matrices may not be skew-symmetric
- Reason: safety
- Output: none
- Upstream: not checked
- Here: an error

### FMM-D003: Values in `integer` files must be integers
- Reason: safety
- Output: none
- Upstream: not checked
- Here: an error

### FMM-D004: Data lines are limited to 1024 characters
- Reason: safety
- Output: none
- Upstream: no limit
- Here: an error for longer ones

Comments may be longer.

### FMM-D005: A negative element count in a vector header is a parse error
- Reason: safety
- Output: none
- Upstream: a failed allocation
- Here: a parse error

### FMM-D006: Writers check everything before writing anything
- Reason: safety
- Output: none
- Upstream: does not check
- Here: rejects indices outside the matrix, and values that do not match the header's field type

## More lenient than upstream

### FMM-D007: Invalid UTF-8 is accepted in comments
- Reason: feature
- Output: none
- Upstream: unknown
- Here: replaced; it is an error in numbers

### FMM-D008: `ThrowOutOfRange` rejects overflow only
- Reason: feature
- Output: content
- Upstream: rejects underflow too
- Here: values that underflow are read as the nearest representable number

## Different results

### FMM-D009: `generalize_coordinate_diagnonal_values` has no effect
- Reason: unsupported
- Output: content
- Upstream: repeats diagonal elements, or pads them with a zero, in triplet reads with `generalize_symmetry_app = false`
- Here: diagonal elements are never repeated or padded with a zero

### FMM-D010: Exponents are written without zero padding
- Reason: api
- Output: formatting
- Upstream: `1.5e-05`
- Here: `1.5e-5`

### FMM-D011: The default precision writes no exponent
- Reason: api
- Output: formatting
- Upstream: may write one
- Here: the shortest exact decimal without an exponent, so very large or small values are long

### FMM-D012: Written precision is capped at 400 significant digits
- Reason: safety
- Output: formatting
- Upstream: no cap
- Here: capped, which keeps lines within the standard's length limit

### FMM-D013: More errors carry a line number, and some messages differ
- Reason: feature
- Output: none
- Upstream: its own messages
- Here: more line numbers

## API and implementation

### FMM-D014: Function names carry the upstream source line
- Reason: api
- Output: none
- Upstream: no such names
- Here: such as `read_matrix_market_triplet_line_126`

### FMM-D015: Errors are returned as `Result`
- Reason: api
- Output: none
- Upstream: thrown
- Here: returned

### FMM-D016: Writers run on one thread and in memory
- Reason: api
- Output: none
- Upstream: writes in chunks, and can use several threads
- Here: takes `Vec`s, and builds the whole body in memory before writing it

### FMM-D017: Threaded triplet reads use scoped threads
- Reason: safety
- Output: none
- Upstream: a thread pool
- Here: scoped threads and disjoint slices; the crate has no `unsafe` code

### FMM-D018: Bindings for other libraries are not included
- Reason: unsupported
- Output: none
- Upstream: has bindings for Blaze, Eigen, CXSparse, GraphBLAS and Armadillo
- Here: none

## Same as upstream

Where the standard is silent or exceeded:

* The standard does not define repeated coordinates. Dense reads sum them, as upstream. Triplet reads keep each one.
* As upstream, `inf` and `nan` values, `vector` objects, and the `double` and `unsigned-integer` fields are accepted.

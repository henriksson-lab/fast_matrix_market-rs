# Deviations from upstream

Known behavior differences from the original C++ `fast_matrix_market` at commit `b6172c96ef73`.
See also [UPSTREAM_BUGS.md](UPSTREAM_BUGS.md), whose bugs are all avoided here.

## Stricter than upstream

Rules of the Matrix Market standard ([NISTIR 5935](https://math.nist.gov/MatrixMarket/reports/MMformat.ps)) that upstream does not check. Readers and writers both enforce them:

* Coordinate files with symmetry may only list entries on or below the diagonal, and skew-symmetric ones only below it.
  Upstream's own `matrix_coordinate_real_skew-symmetric.mtx` test file breaks this rule and is rejected.
* Hermitian matrices must be complex, and pattern matrices may not be skew-symmetric.
* Values in `integer` files must be integers.
* Data lines are limited to 1024 characters. Comments may be longer.
* Matrices with symmetry must be square.
* Array files with symmetry must contain the whole triangle.

Other checks:

* Values must be entirely numeric: `1.5abc` is an error. Extra fields after the value are still ignored, as upstream.
* A missing value is always an error, never taken from the next line.
* Sizes that overflow or cannot be allocated are errors.
* A negative element count in a vector header is a parse error, rather than a failed allocation.
* Writers reject indices outside the matrix, and CSC/CSR pointers that do not match the matrix dimensions and index count.
  Values must match the header's field type. Everything is validated before anything is written.

## More lenient than upstream

* Invalid UTF-8 is replaced, so it is accepted in comments. It is an error in numbers.
* Writer chunk sizes below 1 act as 1, and negative read chunk sizes as 0.
* A negative `num_threads` means all cores. Large values are capped at four times the core count, or 64 if greater.
* `ThrowOutOfRange` rejects overflow only. Values that underflow are read as the nearest representable number.

## Different results

* `generalize_coordinate_diagnonal_values` has no effect: diagonal elements are never repeated or padded with a zero.
  Upstream does so in triplet reads with `generalize_symmetry_app = false`.
* Exponents are written without zero padding: `1.5e-5`, not `1.5e-05`.
* The default precision writes the shortest exact decimal without an exponent, so very large or small values are long.
* Written precision is capped at 400 significant digits, which keeps lines within the standard's length limit.
* More errors carry a line number, and some messages differ.

## Where the standard is silent or exceeded

* The standard does not define repeated coordinates. Dense reads sum them, as upstream. Triplet reads keep each one.
* As upstream, `inf` and `nan` values, `vector` objects, and the `double` and `unsigned-integer` fields are accepted.

## API and implementation

* Function names carry the upstream source line, such as `read_matrix_market_triplet_line_126`.
* Errors are returned as `Result` instead of thrown.
* Writers take `Vec`s, run on one thread, and build the whole body in memory before writing it.
* Threaded triplet reads use scoped threads and disjoint slices instead of the thread pool. The crate has no `unsafe` code.
* Bindings for Blaze, Eigen, CXSparse, GraphBLAS and Armadillo are not included.

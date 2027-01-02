# fast_matrix_market-rs

Partial Rust translation of [`fast_matrix_market`](https://github.com/alugowski/fast_matrix_market), commit `b6172c96ef73d16b2c10917373bacec1a7583a31`

* 2026-12-30: Hardened against malformed input: no `unsafe` code, errors instead of panics, and stricter validation when reading and writing following the Matrix Market standard. Fixed wrong exponents when writing with an explicit precision, and duplicate coordinates being overwritten instead of summed when read into a dense array
* 2026-08-01: CI added
* 2026-05-10: Ready for testing, speed on par with the original. But be vigilant to early translation bugs


## Scope and delimitations

Out of scope:

* Direct bindings for Blaze, Eigen, CXSparse, GraphBLAS, and Armadillo. Get in touch if these are needed

The option `generalize_coordinate_diagnonal_values` is accepted but has no effect (FMM-D009).

See [DEVIATIONS.md](DEVIATIONS.md) for behavior differences from the original, and [UPSTREAM_BUGS.md](UPSTREAM_BUGS.md) for bugs found in it.

Example sparse coordinate read:

```rust
use fast_matrix_market::app_triplet::read_matrix_market_triplet_line_126;
use fast_matrix_market::types::{
    generalize_coordinate_diagnonal_values_type, out_of_range_behavior, read_options,
};
use std::fs::File;
use std::io::BufReader;

let file = File::open("matrix.mtx")?;
let mut reader = BufReader::new(file);
let options = read_options {
    chunk_size_bytes: 1 << 20,
    generalize_symmetry: true,
    generalize_symmetry_app: true,
    generalize_coordinate_diagnonal_values:
        generalize_coordinate_diagnonal_values_type::ExtraZeroElement,
    parallel_ok: true,
    num_threads: 0,
    float_out_of_range_behavior: out_of_range_behavior::BestMatch,
};

let (nrows, ncols, rows, cols, values) =
    read_matrix_market_triplet_line_126::<f64>(&mut reader, &options)?;
```

## This is an LLM-mediated faithful translation, not the original code

* You can [see how we approach translations here](https://github.com/henriksson-lab/rustification)
* In short, we mostly agree with [this manifesto](https://rewrites.bio/)
* **Check the original GitHub pages for information about the package**. This README is kept sparse on purpose. It is not meant to be the primary source of information.
* Translations are not endorsed by the original authors unless otherwise noted. **Do not send bug
  reports to the original developers**. Use the Rust translation GitHub issues page instead.
* If this is scientific code and you use it for your research:
  * Please cite the original authors
  * Behavior is not guaranteed to be the same as the original version. Be sure to specify the git commit hash of the Rust translation
  * If you like our translations, feel free to also cite [our preprint](https://doi.org/10.48550/arXiv.2608.13029)

## Benchmarks

Time per read of generated 1M x 1M coordinate matrices with 1.5M stored entries; median of 3 runs of 10 reads.
Measured 2026-12-30 on an Apple M5 Pro (`rustc 1.101.0`, Apple clang 21) against the original at commit `b6172c96ef73`,
compiled without its optional `fast_float` dependency, which would speed up its floating-point parsing.

| Matrix | Threads | Rust ms | C++ ms | Rust/C++ |
| --- | ---: | ---: | ---: | ---: |
| real general | 1 | 104 | 109 | 0.95 |
| real general | 8 | 31 | 140 | 0.22 |
| pattern general | 1 | 46 | 55 | 0.83 |
| pattern general | 8 | 13 | 13 | 0.99 |
| complex symmetric | 1 | 138 | 119 | 1.16 |
| complex symmetric | 8 | 32 | 190 | 0.17 |

## Citation

Lugowski, Adam. "fast_matrix_market: Fast and Full-Featured Matrix Market I/O Library". Released 2023-01-12. DOI: 10.5281/zenodo.10223767. URL: https://github.com/alugowski/fast_matrix_market

## License

BSD-2-Clause

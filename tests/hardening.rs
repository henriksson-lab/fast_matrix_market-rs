//! Malformed input and options must give errors, not panics, hangs or out of bounds results.

use fast_matrix_market::app_array::{
    read_matrix_market_array_line_82, write_matrix_market_array_line_94,
};
use fast_matrix_market::app_doublet::read_matrix_market_doublet_line_66;
use fast_matrix_market::app_triplet::{
    read_matrix_market_triplet_line_126, triplet_value_type, write_matrix_market_csc_line_173,
    write_matrix_market_triplet_line_140,
};
use fast_matrix_market::field_conv;
use fast_matrix_market::thirdparty_task_thread_pool as tp;
use fast_matrix_market::types::*;
use std::io::{BufReader, Read};

fn options(num_threads: i64, chunk_size_bytes: i64) -> read_options {
    read_options {
        chunk_size_bytes,
        generalize_symmetry: true,
        generalize_symmetry_app: true,
        generalize_coordinate_diagnonal_values:
            generalize_coordinate_diagnonal_values_type::ExtraZeroElement,
        parallel_ok: true,
        num_threads,
        float_out_of_range_behavior: out_of_range_behavior::BestMatch,
    }
}

fn write_opts(chunk_size_values: i64, precision: i64) -> write_options {
    write_options {
        chunk_size_values,
        parallel_ok: false,
        num_threads: 1,
        precision,
        always_comment: false,
        fill_header_field_type: true,
    }
}

type Triplets<V> = (i64, i64, Vec<i64>, Vec<i64>, Vec<V>);

/// Read sequentially and threaded. Both must agree, and yield only in-bounds indices.
fn read<V: triplet_value_type + PartialEq + std::fmt::Debug>(body: &[u8]) -> Option<Triplets<V>> {
    let sequential = read_matrix_market_triplet_line_126::<V>(&mut &body[..], &options(1, 1));
    for chunk_size in [1, 1 << 20] {
        let threaded =
            read_matrix_market_triplet_line_126::<V>(&mut &body[..], &options(3, chunk_size));
        let text = String::from_utf8_lossy(body);
        match (&sequential, &threaded) {
            // Debug formatting, so that NaN equals itself.
            (Ok(a), Ok(b)) => assert_eq!(format!("{a:?}"), format!("{b:?}"), "{text}"),
            (Err(_), Err(_)) => {}
            _ => panic!("sequential {sequential:?} but threaded {threaded:?} for {text}"),
        }
    }
    let ret = sequential.ok()?;
    assert!(ret.2.iter().all(|row| (0..ret.0).contains(row)));
    assert!(ret.3.iter().all(|col| (0..ret.1).contains(col)));
    assert!(ret.2.len() == ret.3.len() && ret.2.len() == ret.4.len());
    Some(ret)
}

#[test]
fn malformed_files_are_errors() {
    for body in [
        "matrix coordinate real general\n1 1 9223372036854775807\n",
        "matrix coordinate real general\n1 1 1152921504606846975\n",
        "matrix coordinate real general\n2 2 1\n1 1 1\n2 2 2\n",
        "matrix coordinate real general\n2 2 3\n1 1 1\n2 2 2\n",
        "matrix coordinate real general\n2 2 1\n3 1 1\n",
        "matrix coordinate real symmetric\n5 1 1\n5 1 1.0\n",
        "matrix array real general\n4294967296 4294967296\n",
        "matrix array real general\n0 0\n1\n",
        "matrix array real general\n0 5\n1\n",
        "matrix array real symmetric\n2 3\n1\n2\n3\n",
        "matrix array real symmetric\n3 3\n1\n",
        "matrix array real skew-symmetric\n1 1\n1\n",
        "matrix array real skew-symmetric\n2 2\n1\n2\n",
        "vector array real general\n0\n1\n",
        "vector coordinate real general\n5 -1\n",
        "vector coordinate real symmetric\n5 1\n1 1\n",
    ] {
        let body = format!("%%MatrixMarket {body}");
        assert_eq!(read::<f64>(body.as_bytes()), None, "{body}");
        for threads in [1, 3] {
            let options = options(threads, 1);
            let array = read_matrix_market_array_line_82::<f64>(
                &mut body.as_bytes(),
                storage_order::row_major,
                &options,
            );
            assert!(array.is_err(), "{body}");
            let doublet = read_matrix_market_doublet_line_66::<f64>(&mut body.as_bytes(), &options);
            assert!(doublet.is_err(), "{body}");
        }
    }
    let huge = "%%MatrixMarket matrix coordinate real general\n4294967296 4294967296 1\n1 1 1\n";
    assert!(read_matrix_market_array_line_82::<f64>(
        &mut huge.as_bytes(),
        storage_order::row_major,
        &options(1, 1)
    )
    .is_err());
}

#[test]
fn trailing_junk_in_values() {
    let read_value = |format: &str, field: &str, value: &str| {
        let size = if format == "array" {
            "1 1\n"
        } else {
            "1 1 1\n1 1 "
        };
        let body = format!("%%MatrixMarket matrix {format} {field} general\n{size}{value}\n");
        let generic = read::<Vec<f64>>(body.as_bytes()).map(|ret| ret.4[0].clone());
        if field == "real" {
            let fast = read::<f64>(body.as_bytes()).map(|ret| vec![ret.4[0]]);
            assert_eq!(format!("{fast:?}"), format!("{generic:?}"), "{body}");
        }
        generic
    };
    for format in ["array", "coordinate"] {
        for bad in ["1.5abc", "1.5e", "1.5e+", "1,5", "1.5.2", "infx", "0x10"] {
            assert_eq!(read_value(format, "real", bad), None, "{bad}");
            assert_eq!(read_value(format, "complex", &format!("1 {bad}")), None);
            assert_eq!(read_value(format, "complex", &format!("{bad} 1")), None);
        }
        for good in ["1.5", "+1.5e+0", "15.E-1", " 1.5 \t\r"] {
            assert_eq!(read_value(format, "real", good), Some(vec![1.5]), "{good}");
        }
        for good in ["inf", "-Infinity", "nan", "NaN(12)"] {
            assert!(read_value(format, "real", good).is_some(), "{good}");
        }
    }
}

#[test]
fn dense_reads_sum_duplicates() {
    fn read_dense<V>(body: &str, order: storage_order) -> Vec<V>
    where
        V: triplet_value_type
            + fast_matrix_market::parse_handlers::dense_parse_value
            + std::fmt::Debug,
    {
        let body = format!("%%MatrixMarket matrix coordinate {body}");
        let read = |threads| {
            read_matrix_market_array_line_82::<V>(&mut body.as_bytes(), order, &options(threads, 1))
                .unwrap()
        };
        let ret = read(1);
        assert_eq!(format!("{ret:?}"), format!("{:?}", read(3)));
        ret
    }
    let general = "real general\n2 2 3\n1 2 1\n1 2 2\n2 2 5\n";
    let row_major = read_dense::<f64>(general, storage_order::row_major);
    assert_eq!(row_major, [0.0, 3.0, 0.0, 5.0]);
    let col_major = read_dense::<f64>(general, storage_order::col_major);
    assert_eq!(col_major, [0.0, 0.0, 3.0, 5.0]);
    // Mirrored elements are summed too, but the diagonal is not doubled.
    let symmetric = "real symmetric\n2 2 3\n2 1 1\n2 1 2\n2 2 5\n";
    let values = read_dense::<f64>(symmetric, storage_order::row_major);
    assert_eq!(values, [0.0, 3.0, 3.0, 5.0]);
    let complex = "complex general\n1 1 2\n1 1 1 2\n1 1 3 4\n";
    let values = read_dense::<(f64, f64)>(complex, storage_order::row_major);
    assert_eq!(values, [(4.0, 6.0)]);
}

/// Rules of the Matrix Market specification, NISTIR 5935.
#[test]
fn violations_of_the_standard_are_errors() {
    for body in [
        "matrix coordinate real symmetric\n2 2 2\n2 1 3\n1 2 3\n",
        "matrix coordinate real symmetric\n2 2 1\n1 2 3\n",
        "matrix coordinate pattern symmetric\n2 2 1\n1 2\n",
        "matrix coordinate complex hermitian\n2 2 1\n1 2 3 0\n",
        "matrix coordinate real skew-symmetric\n2 2 1\n1 1 3\n",
        "matrix coordinate real hermitian\n1 1 1\n1 1 3\n",
        "matrix coordinate pattern skew-symmetric\n2 2 1\n2 1\n",
        "matrix coordinate integer general\n1 1 1\n1 1 1.5\n",
        "matrix array integer general\n1 1\n1e3\n",
        "matrix coordinate unsigned-integer general\n1 1 1\n1 1 -1\n",
    ] {
        let body = format!("%%MatrixMarket {body}");
        assert_eq!(read::<f64>(body.as_bytes()), None, "{body}");
        assert_eq!(read::<(f64, f64)>(body.as_bytes()), None, "{body}");
        assert_eq!(read::<()>(body.as_bytes()), None, "{body}");
        for threads in [1, 3] {
            let mut input = body.as_bytes();
            let order = storage_order::row_major;
            let options = options(threads, 1);
            assert!(
                read_matrix_market_array_line_82::<(f64, f64)>(&mut input, order, &options)
                    .is_err()
            );
        }
    }
    let integers = "%%MatrixMarket matrix coordinate integer general\n1 1 2\n1 1 -7\n1 1 +8\n";
    assert_eq!(read::<f64>(integers.as_bytes()).unwrap().4, [-7.0, 8.0]);
}

#[test]
fn line_length_limit() {
    for (header, line) in [
        ("matrix coordinate real general\n9 9 1\n", "1 1 5"),
        ("vector coordinate real general\n9 1\n", "1 5"),
        ("matrix array real general\n1 1\n", "5"),
    ] {
        for (length, ending, ok) in [
            (1024, "\n", true),
            (1024, "\r\n", true),
            (1024, "", true),
            (1025, "\n", false),
            (1025, "\r\n", false),
            (1025, "", false),
            (60_000, "\n", false),
        ] {
            let comment = "x".repeat(5000);
            let body = format!("%%MatrixMarket {header}{line:<length$}{ending}").replacen(
                '\n',
                &format!("\n%{comment}\n"),
                1,
            );
            for chunk_size in [1, 4100, 4500, 1 << 20] {
                for threads in [1, 3] {
                    let options = options(threads, chunk_size);
                    let ret =
                        read_matrix_market_triplet_line_126::<f64>(&mut body.as_bytes(), &options);
                    let message = ret.as_ref().err().map_or("", |err| &err.msg);
                    assert_eq!(ret.is_ok(), ok, "{length} {chunk_size} {threads} {message}");
                    assert!(ok || message.contains("longer than 1024"), "{message}");
                    let order = storage_order::row_major;
                    let array = read_matrix_market_array_line_82::<f64>(
                        &mut body.as_bytes(),
                        order,
                        &options,
                    );
                    assert_eq!(array.is_ok(), ok);
                }
            }
        }
    }
}

#[test]
fn symmetric_array_is_the_same_with_threads() {
    let body = "%%MatrixMarket matrix array real symmetric\n3 3\n1\n2\n3\n4\n5\n6\n";
    assert_eq!(read::<f64>(body.as_bytes()).unwrap().4.len(), 9);
}

#[test]
fn failing_reader_is_an_error() {
    struct Failing;
    impl Read for Failing {
        fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::ConnectionReset.into())
        }
    }
    fn check<V: triplet_value_type>(field: &str, line: &str) {
        let body = format!("%%MatrixMarket matrix coordinate {field} general\n9 9 5000\n")
            + &line.repeat(4000);
        for threads in [1, 4] {
            let mut reader = BufReader::new(body.as_bytes().chain(Failing));
            let result =
                read_matrix_market_triplet_line_126::<V>(&mut reader, &options(threads, 5000));
            assert_eq!(result.err().unwrap().msg, "I/O error");
        }
    }
    check::<f64>("real", "1 2 3.5\n");
    check::<()>("pattern", "1 2\n");
    check::<(f64, f64)>("complex", "1 2 3.5 4.5\n");
    check::<Vec<f64>>("real", "1 2 3.5\n");
}

#[test]
fn non_utf8() {
    let good = b"%%MatrixMarket matrix coordinate real general\n% caf\xe9\n1 1 1\n1 1 2\n";
    assert_eq!(read::<f64>(good).unwrap().4, [2.0]);
    let bad = b"%%MatrixMarket matrix coordinate real general\n1 1 1\n1 1 \xff\n";
    assert_eq!(read::<f64>(bad), None);
}

#[test]
fn extreme_read_options() {
    let body = "%%MatrixMarket matrix coordinate real general\n1 1 1\n1 1 2\n";
    for (threads, chunk_size) in [(1, i64::MAX), (0, i64::MIN), (i64::MAX, 0)] {
        let options = options(threads, chunk_size);
        let ret = read_matrix_market_triplet_line_126::<f64>(&mut body.as_bytes(), &options);
        assert_eq!(ret.unwrap().4, [2.0]);
    }
}

#[test]
fn mutated_files() {
    let seeds = [
        "%%MatrixMarket matrix coordinate real general\n%c\n3 4 3\n1 1 1.5\n2 4 -2e3\n3 2 inf\n",
        "%%MatrixMarket matrix coordinate complex hermitian\n3 3 2\n1 1 1 0\n3 1 2 -1\n",
        "%%MatrixMarket matrix coordinate pattern symmetric\n3 3 2\n1 1\n3 1\n",
        "%%MatrixMarket matrix array real skew-symmetric\n3 3\n1\n2\n3\n",
        "%%MatrixMarket matrix array integer general\n2 2\n1\n2\n3\n4\n",
        "%%MatrixMarket vector coordinate real general\n5 2\n1 1\n5 2\n",
    ];
    let mut state = 1u64;
    let mut random = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n as u64) as usize
    };
    for i in 0..3000 {
        let mut body = seeds[i % seeds.len()].as_bytes().to_vec();
        for _ in 0..1 + random(3) {
            let at = random(body.len());
            match random(3) {
                0 => body[at] = b"0123456789 \n\r-+.e%\xff"[random(19)],
                1 => drop(body.remove(at)),
                _ => body.insert(at, b"0123456789 \n\r-+.e%\xff"[random(19)]),
            }
        }
        read::<f64>(&body);
        read::<(f64, f64)>(&body);
        read::<()>(&body);
        read::<Vec<f64>>(&body);
    }
}

#[test]
fn writers_reject_bad_input_and_terminate() {
    let header = matrix_market_header_line_50(3, 3);
    let triplet = |rows: Vec<i64>, options: &write_options| {
        let mut out = Vec::new();
        let n = rows.len();
        write_matrix_market_triplet_line_140(
            &mut out,
            header.clone(),
            rows,
            vec![0; n],
            vec![1.0; n],
            options,
        )
        .map(|()| String::from_utf8(out).unwrap())
    };
    for bad in [-1, 3, i64::MAX] {
        assert!(triplet(vec![bad], &write_opts(10, -1)).is_err());
    }
    for chunk_size in [i64::MIN, 0, i64::MAX] {
        let out = triplet(vec![0, 1, 2], &write_opts(chunk_size, -1)).unwrap();
        assert!(out.ends_with("3 3 3\n1 1 1\n2 1 1\n3 1 1\n"), "{out}");
    }
    let csc = |indptr: Vec<usize>, options: &write_options| {
        write_matrix_market_csc_line_173(
            &mut Vec::new(),
            header.clone(),
            indptr,
            vec![0, 1],
            vec![1.0, 2.0],
            false,
            options,
        )
    };
    csc(vec![0, 1, 1, 2], &write_opts(-5, -1)).unwrap();
    for bad in [vec![], vec![0, 1, 9, 2], vec![0, 1, 2], vec![0, 1, 1, 1]] {
        assert!(csc(bad, &write_opts(10, -1)).is_err());
    }
    let array = |nrows, ncols, len| {
        write_matrix_market_array_line_94(
            &mut Vec::new(),
            matrix_market_header_line_50(nrows, ncols),
            vec![1.0; len],
            storage_order::row_major,
            &write_opts(10, -1),
        )
    };
    array(0, i64::MAX, 0).unwrap();
    assert!(array(-1, -1, 1).is_err());
    assert!(array(1 << 32, 1 << 32, 0).is_err());
}

#[test]
fn number_formatting() {
    let format = field_conv::value_to_string_line_601;
    assert_eq!(format(1.5e10, 2), "1.5e+10");
    assert_eq!(format(1.5e-10, 3), "1.5e-10");
    assert_eq!(format(2.0, i32::MAX), "2");
}

#[test]
fn field_positions_are_checked() {
    assert!(field_conv::read_int_from_chars_line_72("é", 0, 1).is_err());
    assert!(field_conv::read_float_line_234("1", usize::MAX).is_err());
}

#[test]
fn pool_failures_do_not_hang() {
    let mut pool = tp::task_thread_pool_line_137(2);
    let rx = tp::std_future_r_submit_line_248::<_, ()>(&mut pool, || panic!("expected test panic"));
    assert!(rx.recv().is_err());
    tp::pause_line_210(&mut pool);
    let queued = tp::std_future_r_submit_line_248(&mut pool, || 1);
    tp::stop_all_threads_line_356(&mut pool);
    assert!(queued.recv().is_err());
    let late = tp::std_future_r_submit_line_248(&mut pool, || 1);
    assert!(late.recv().is_err());
    drop(pool);
}

#[test]
fn writers_follow_the_standard() {
    use fast_matrix_market::app_generator::write_matrix_market_generated_triplet_line_81;
    use fast_matrix_market::formatters::write_value_type;

    /// Write through every coordinate writer. All must agree.
    fn write<V: write_value_type>(
        symmetry: symmetry_type,
        field: Option<field_type>,
        (row, col): (i64, i64),
        value: V,
        generator: fn(i64) -> (i64, i64, V),
    ) -> Option<String> {
        let mut header = matrix_market_header_line_50(2, 2);
        header.symmetry = symmetry;
        let mut options = write_opts(10, -1);
        if let Some(field) = field {
            header.field = field;
            options.fill_header_field_type = false;
        }
        let pointers = |index: i64| {
            if index == 0 {
                vec![0, 1, 1]
            } else {
                vec![0, 0, 1]
            }
        };
        let (mut a, mut b, mut c, mut d) = (vec![], vec![], vec![], vec![]);
        let values = vec![value];
        let results = [
            write_matrix_market_triplet_line_140(
                &mut a,
                header.clone(),
                vec![row],
                vec![col],
                values.clone(),
                &options,
            ),
            write_matrix_market_csc_line_173(
                &mut b,
                header.clone(),
                pointers(col),
                vec![row],
                values.clone(),
                false,
                &options,
            ),
            write_matrix_market_csc_line_173(
                &mut c,
                header.clone(),
                pointers(row),
                vec![col],
                values,
                true,
                &options,
            ),
            write_matrix_market_generated_triplet_line_81(&mut d, header, 1, generator, &options),
        ];
        let ok = results[0].is_ok();
        assert!(
            results.iter().all(|result| result.is_ok() == ok),
            "{results:?}"
        );
        assert!(a == b && a == c && a == d);
        // Nothing is written on error, and whatever is written can be read back.
        assert_eq!(ok, !a.is_empty());
        if ok {
            assert!(read::<(f64, f64)>(&a).is_some());
        }
        ok.then(|| String::from_utf8(a).unwrap())
    }

    use field_type::{complex, integer, unsigned_integer};
    use symmetry_type::{general, hermitian, skew_symmetric, symmetric};
    let (lower, upper, diagonal) = ((1, 0), (0, 1), (1, 1));
    let real = |symmetry, position| {
        let generator = match position {
            (1, 0) => |_| (1, 0, 2.0),
            (0, 1) => |_| (0, 1, 2.0),
            _ => |_| (1, 1, 2.0),
        };
        write(symmetry, None, position, 2.0, generator).is_some()
    };
    assert!(real(general, lower) && real(general, upper) && real(general, diagonal));
    assert!(real(symmetric, lower) && !real(symmetric, upper) && real(symmetric, diagonal));
    assert!(real(skew_symmetric, lower) && !real(skew_symmetric, upper));
    assert!(!real(skew_symmetric, diagonal) && !real(hermitian, lower));
    assert!(write(hermitian, None, lower, (1.0, 2.0), |_| (1, 0, (1.0, 2.0))).is_some());
    assert!(write(symmetric, None, lower, (), |_| (1, 0, ())).is_some());
    assert!(write(skew_symmetric, None, lower, (), |_| (1, 0, ())).is_none());

    assert!(write(general, Some(integer), lower, -2.0, |_| (1, 0, -2.0)).is_some());
    assert!(write(general, Some(integer), lower, 1.5, |_| (1, 0, 1.5)).is_none());
    assert!(write(general, Some(unsigned_integer), lower, -2.0, |_| (
        1, 0, -2.0
    ))
    .is_none());
    assert!(write(general, Some(complex), lower, 1.0, |_| (1, 0, 1.0)).is_none());
}

#[test]
fn longest_written_line_can_be_read() {
    let value = (-f64::MIN_POSITIVE * 1.1, -f64::MAX / 3.0);
    for precision in [-1, i64::MAX] {
        let mut out = Vec::new();
        write_matrix_market_triplet_line_140(
            &mut out,
            matrix_market_header_line_50(i64::MAX, i64::MAX),
            vec![i64::MAX - 1],
            vec![i64::MAX - 1],
            vec![value],
            &write_opts(10, precision),
        )
        .unwrap();
        assert_eq!(read::<(f64, f64)>(&out).unwrap().4, [value]);
    }
}

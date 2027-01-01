# C library

See [the C API guide](../docs/c-api.md) for building, errors and the full API.

## Number types

Use `double` for plain calls and `float` for `_f32`. For example,
`rm_sections_torsion_circle_f32(2.0f, &out, NULL)` writes about `1.5707964` to a float.
`rm_sections_torsion_circle_ratio((rm_ratio){2, 1}, &out, NULL)` writes about
`1.5707963267948966` to a double. `rm_sections_torsion_circle_i64(INT64_C(2), &out, NULL)`
writes the same double. Use a separate output of the required type for each call.

The ratio input has signed 64-bit `num` and `den` fields. A zero denominator is an error.
The index marks the present ratio results as rounded doubles. Integers must fit exactly
in a double: 2^53 + 1 is rejected. C otherwise silently converts an `int64_t` to double,
even above 2^53, so `_i64` gives a checked route. An `int32_t` enters it without loss.

The [C coverage table](../docs/c-number-forms.tsv) records every shared index row and
its availability or reason. Array and structure inputs (`polygon`, `polygon_plastic`,
`composite`, FEM and thin-wall torsion) retain their float forms; ratio conversion would
need caller buffers. The library allocates nothing. `principal` has no ratio or integer
form in the shared index; Rust APIs without a plain C binding have no added C form.

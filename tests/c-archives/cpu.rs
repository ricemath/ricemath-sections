//! Tells whether this processor has an x86-64 level.
//! Usage: cpu-check <x86-64-v3|x86-64-v4>
//! Exit 0: the level is present. Exit 2: v4 is absent (build only). Exit 1: v3 is absent or bad use.
#[cfg(target_arch = "x86_64")]
fn v3() -> bool {
    use std::arch::is_x86_feature_detected as has;
    has!("avx")
        && has!("avx2")
        && has!("bmi1")
        && has!("bmi2")
        && has!("f16c")
        && has!("fma")
        && has!("lzcnt")
        && has!("movbe")
}

#[cfg(target_arch = "x86_64")]
fn v4() -> bool {
    use std::arch::is_x86_feature_detected as has;
    v3() && has!("avx512f")
        && has!("avx512bw")
        && has!("avx512cd")
        && has!("avx512dq")
        && has!("avx512vl")
}

#[cfg(not(target_arch = "x86_64"))]
fn v3() -> bool {
    false
}

#[cfg(not(target_arch = "x86_64"))]
fn v4() -> bool {
    false
}

fn main() {
    let code = match std::env::args().nth(1).as_deref() {
        Some("x86-64-v3") if v3() => 0,
        Some("x86-64-v4") if v4() => 0,
        Some("x86-64-v4") if v3() => 2,
        _ => 1,
    };
    std::process::exit(code);
}

//! The error record belongs to the calling thread: many threads give the results of one thread.

#[cfg(test)]
mod tests {

    use ricemath_sections_capi::{
        RmSectionsError, RmSectionsSection, rm_sections_last_error, rm_sections_polygon,
        rm_sections_rectangle, rm_sections_regular_polygon,
    };
    use std::{sync::Barrier, time::Instant};

    const THREADS: usize = 4;
    const PASSES: usize = 5;

    struct Row {
        item: &'static str,
        case: &'static str,
        p: Vec<f64>,
    }

    // Status, the 24 result bits and the record of the calling thread.
    type Outcome = (i32, [u64; 24], RmSectionsError);

    fn sides(value: f64) -> u32 {
        // Match `as u32`: truncate, saturate, and map NaN to zero.
        value
            .clamp(0.0, f64::from(u32::MAX))
            .trunc()
            .to_string()
            .parse()
            .unwrap_or(0)
    }

    fn rows() -> Vec<Row> {
        include_str!("../../tests/fixtures/sections.tsv")
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| {
                let mut fields = line.split('\t');
                let item = fields.next().expect("item");
                if !["rectangle", "polygon", "regular_polygon"].contains(&item) {
                    return None;
                }
                let case = fields.next().expect("case");
                let params = fields.next().expect("params");
                let p = if params == "-" {
                    Vec::new()
                } else {
                    params
                        .split(',')
                        .map(|v| v.parse::<f64>().expect("numeric input"))
                        .collect()
                };
                Some(Row { item, case, p })
            })
            .collect()
    }

    fn marker() -> RmSectionsSection<f64> {
        let m = -123.25;
        RmSectionsSection {
            area: m,
            cx: m,
            cy: m,
            ixx: m,
            iyy: m,
            ixy: m,
            polar: m,
            i1: m,
            i2: m,
            theta: m,
            rx: m,
            ry: m,
            r1: m,
            r2: m,
            c_left: m,
            c_right: m,
            c_bottom: m,
            c_top: m,
            zx_bottom: m,
            zx_top: m,
            zy_left: m,
            zy_right: m,
            zpx: m,
            zpy: m,
        }
    }

    fn call(row: &Row) -> Outcome {
        let p = &row.p;
        let mut s = marker();
        let out = &raw mut s;
        let status = match row.item {
            "rectangle" => {
                // SAFETY: out is a live, aligned, exclusively borrowed section.
                unsafe { rm_sections_rectangle(p[0], p[1], out) }
            }
            "polygon" => {
                // SAFETY: p is live and aligned, even when empty; out is disjoint.
                unsafe { rm_sections_polygon(p.as_ptr(), p.len() / 2, out) }
            }
            "regular_polygon" => {
                // SAFETY: out is a live, aligned, exclusively borrowed section.
                unsafe { rm_sections_regular_polygon(sides(p[0]), p[1], out) }
            }
            item => panic!("unknown fixture item {item}"),
        };
        let mut record = RmSectionsError {
            count: 0,
            status: -1,
            name: [0; 28],
            reason: [0; 80],
        };
        // SAFETY: record is a live, aligned, exclusively borrowed error record.
        unsafe {
            rm_sections_last_error(&raw mut record);
        }
        let bits = [
            s.area,
            s.cx,
            s.cy,
            s.ixx,
            s.iyy,
            s.ixy,
            s.polar,
            s.i1,
            s.i2,
            s.theta,
            s.rx,
            s.ry,
            s.r1,
            s.r2,
            s.c_left,
            s.c_right,
            s.c_bottom,
            s.c_top,
            s.zx_bottom,
            s.zx_top,
            s.zy_left,
            s.zy_right,
            s.zpx,
            s.zpy,
        ]
        .map(f64::to_bits);
        (status, bits, record)
    }

    #[test]
    fn many_threads_give_the_results_of_one_thread() {
        let start = Instant::now();
        let rows = rows();
        for item in ["rectangle", "polygon", "regular_polygon"] {
            assert!(rows.iter().any(|r| r.item == item), "no rows for {item}");
        }
        let want: Vec<Outcome> = rows.iter().map(call).collect();
        let errors = want.iter().filter(|o| o.0 != 0).count();
        assert!(errors > 0 && errors < rows.len(), "need values and errors");
        // The barrier makes the threads start their calls together.
        let barrier = Barrier::new(THREADS);
        std::thread::scope(|scope| {
            for thread in 0..THREADS {
                let (rows, want, barrier) = (&rows, &want, &barrier);
                scope.spawn(move || {
                    let first = thread * rows.len() / THREADS;
                    barrier.wait();
                    for step in 0..PASSES * rows.len() {
                        let i = (first + step) % rows.len();
                        assert_eq!(
                            call(&rows[i]),
                            want[i],
                            "thread {thread}: {} {}",
                            rows[i].item,
                            rows[i].case
                        );
                    }
                });
            }
        });
        eprintln!(
            "sections.tsv: {} rows, {errors} errors, {THREADS} threads, {PASSES} passes, {:?}",
            rows.len(),
            start.elapsed()
        );
    }
}

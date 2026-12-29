use chrono::{Days, NaiveDate};
use habit_tracker::dates::format_iso;
use habit_tracker::merge::merge_by_key;
use habit_tracker::strength_rows::epley_1rm;
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone)]
struct BenchRow {
    id: String,
    updated_at: String,
    val: usize,
}

fn main() {
    let mut local = Vec::with_capacity(5000);
    let mut remote = Vec::with_capacity(5000);
    for i in 0..5000 {
        local.push(BenchRow {
            id: format!("id-{}", i),
            updated_at: "2026-11-01T10:00:00.000Z".to_string(),
            val: i,
        });
        remote.push(BenchRow {
            id: format!("id-{}", i + 2500),
            updated_at: if i % 2 == 0 {
                "2026-11-02T10:00:00.000Z".to_string()
            } else {
                "2026-10-01T10:00:00.000Z".to_string()
            },
            val: i * 2,
        });
    }

    for _ in 0..20 {
        black_box(merge_by_key(
            &local,
            &remote,
            |x| x.id.clone(),
            |l, r| if l.updated_at >= r.updated_at { l.clone() } else { r.clone() },
        ));
    }

    let t0 = Instant::now();
    let mut count = 0usize;
    for _ in 0..200 {
        let merged = merge_by_key(
            &local,
            &remote,
            |x| x.id.clone(),
            |l, r| if l.updated_at >= r.updated_at { l.clone() } else { r.clone() },
        );
        count += black_box(merged.len());
    }
    println!(
        "rust_mergeByKey_5kx5k_200x_ms={:.2} len={}",
        t0.elapsed().as_secs_f64() * 1000.0,
        count
    );

    let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    for _ in 0..20 {
        for d in 0..365u64 {
            black_box(format_iso(start.checked_add_days(Days::new(d)).unwrap()));
        }
    }
    let t0 = Instant::now();
    let mut len_sum = 0usize;
    for _ in 0..200 {
        for d in 0..365u64 {
            len_sum += black_box(format_iso(start.checked_add_days(Days::new(d)).unwrap())).len();
        }
    }
    println!(
        "rust_dateGrid_365d_200x_ms={:.2} sum={}",
        t0.elapsed().as_secs_f64() * 1000.0,
        len_sum
    );

    let t0 = Instant::now();
    let mut e_sum = 0.0_f64;
    for i in 1..=1_000_000_i32 {
        e_sum += black_box(epley_1rm(60.0 + f64::from(i % 100), 1 + (i % 15)));
    }
    println!(
        "rust_epley1RM_1M_ms={:.2} sum={:.1}",
        t0.elapsed().as_secs_f64() * 1000.0,
        e_sum
    );
    let _ = local[0].val;
}

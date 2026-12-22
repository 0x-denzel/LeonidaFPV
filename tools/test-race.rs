//! Offline test from the project root (build/liblibm.rlib as in BUILDING.md):
//! rustc --edition 2021 --test --extern libm=build/liblibm.rlib tools/test-race.rs -o build/test-race.exe
extern crate alloc;

#[path = "../mod/src/race_run.rs"]
#[allow(dead_code)]
mod race_run;
use race_run::{clock, line, medal, Trail, Watch};

#[test]
fn clock_is_cut_off() {
    assert_eq!(clock(72_399), "1:12.3");
    assert_eq!(clock(5_099), "0:05.0");
    assert_eq!(clock(-5), "0:00.0");
}

#[test]
fn medals() {
    assert_eq!(medal(90_000, 100_000), Some(("GOLD", 90_000)));
    assert_eq!(medal(90_001, 100_000), Some(("SILVER", 95_000)));
    assert_eq!(medal(100_000, 100_000), Some(("BRONZE", 100_000)));
    assert_eq!(medal(100_001, 100_000), None);
}

#[test]
fn lines() {
    assert_eq!(line(4, 1, 72_300, 0, 100_000).unwrap(), "1:12.3   GOLD 1:30.0   -0:17.7");
    assert_eq!(line(4, 1, 101_000, 0, 100_000).unwrap(), "1:41.0   OUT OF TIME");
    assert_eq!(line(4, 1, 5_000, 0, 0).unwrap(), "0:05.0");
    assert_eq!(line(6, 1, 0, 94_000, 100_000).unwrap(), "FINISHED 1:34.0   SILVER");
    assert_eq!(line(7, 1, 0, 94_000, 0).unwrap(), "FINISHED 1:34.0");
    assert_eq!(line(6, 1, 0, 0, 100_000), None);
    assert_eq!(line(3, 1, 0, 0, 100_000), None);
    assert_eq!(line(4, 0, 5_000, 0, 0), None); // free flight
    assert_eq!(line(-1, -1, 5_000, 0, 0), None);
}

#[test]
fn a_new_run_goes_back_to_the_start() {
    let mut w = Watch::default();
    for s in [0, 1, 2, 3, 4] {
        assert!(!w.step(s, 1000), "first run, state {s}");
    }
    assert_eq!(w.elapsed(4500), 3500);
    assert!(!w.step(5, 9000));
    assert!(!w.step(1, 9100));
    assert!(w.step(2, 9200));
    assert!(!w.step(3, 9300)); // once
    assert!(!w.step(4, 10_000));
    assert_eq!(w.elapsed(10_250), 250);
    assert!(!w.step(6, 20_000));
    assert!(!w.step(7, 21_000));
    assert!(w.step(4, 30_000)); // the reader missed the states between
}

#[test]
fn goes_back_along_the_line() {
    let mut t = Trail::default();
    assert!(t.back().is_none()); // the start
    for i in 0..30u64 {
        t.push(i * 500, [i as f32 * 5.0, 0.0, 10.0], [10.0, 0.0, 0.0]);
        t.push(i * 500 + 100, [999.0; 3], [10.0, 0.0, 0.0]); // too soon
        t.push(i * 500 + 499, [999.0; 3], [0.5, 0.0, -9.0]); // falling, not flying on
    }
    let (at, heading) = t.back().unwrap();
    assert_eq!(at[0], 24.0 * 5.0); // the sixth newest: 2.5 to 3 s back
    assert!((heading + core::f32::consts::FRAC_PI_2).abs() < 1e-5); // east
    assert!(t.back().unwrap().0[0] < at[0]); // further on the second time
    for _ in 0..10 { t.back(); }
    assert!(t.back().is_none());
}

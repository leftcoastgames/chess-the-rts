//! bench.rs — the D13 perf gate (decision-log D13, tracked in techContext's
//! performance table).  The PURE release tick at the three scenario scales:
//! no hashing, no fixtures, just update() in a loop.  Release build: RUN_BENCH=1 cargo test --release -p sim-core --test bench -- --nocapture Per-phase breakdown: BENCH_PHASES=1 (the env-gated timers in update()).
/// the jam probe (02d-tweaks-3/4): the collision-window tick cost, now
/// parameterizable — JAM_COURSE (default PARADE) / JAM_LEVEL (default 1).
/// Pair with BENCH_PHASES=1 + CONTACT_PHASES=1 for the attribution split
/// (the FRIEND-LINE jams are the 02d-tweaks-4 evidence run).
#[test]
fn jam_probe() {
    if std::env::var("RUN_BENCH").as_deref() != Ok("1") {
        eprintln!("jam probe skipped (set RUN_BENCH=1, use --release)");
        return;
    }
    let course = std::env::var("JAM_COURSE").unwrap_or_else(|_| "PARADE".into());
    let level = std::env::var("JAM_LEVEL")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1);
    let (mut b, watches) = sim_core::courses::build_course(&course, level);
    for wch in &watches {
        if let Some((ox, oy)) = wch.order {
            b.order_move(wch.formation, ox, oy);
        }
    }
    let dt = 1.0 / 30.0;
    for window in 0..4usize {
        let start = std::time::Instant::now();
        for _ in 0..500 {
            b.update(dt);
        }
        let ms = start.elapsed().as_millis() as f64 / 500.0;
        eprintln!(
            "{} L{} window {} (ticks {}-{}): {:.2} ms/tick",
            course,
            level,
            window,
            window * 500,
            (window + 1) * 500,
            ms
        );
    }
}

#[test]
fn bench_pure_tick() {
    if std::env::var("RUN_BENCH").as_deref() != Ok("1") {
        eprintln!("bench skipped (set RUN_BENCH=1, use --release): D13's tracked perf numbers");
        return;
    }
    for (level, ticks) in [(1usize, 1500usize), (2, 1500), (3, 600), (4, 600)] {
        let scen = &sim_data::tables::SCENARIOS[level - 1];
        let mut b = sim_core::battle::Battle::new(&sim_core::battle::ScenarioSpec {
            seed: scen.seed,
            map: Some((scen.map_cols, scen.map_rows)),
            men: Some(scen.men),
            red: None,
            blue: None,
        });
        let dt = 1.0 / 30.0;
        let start = std::time::Instant::now();
        for _ in 0..ticks {
            b.update(dt);
        }
        let ms = start.elapsed().as_millis() as f64 / ticks as f64;
        eprintln!(
            "FIELD L{level}: {ticks} ticks, {:.1} ms/tick pure (budget 33.0; the JS reference: 111 ms/tick at 15k)",
            ms
        );
    }
}

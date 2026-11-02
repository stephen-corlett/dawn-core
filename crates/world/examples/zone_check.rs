//! Measures a zone against the world bible and prints what it finds. This is `zone-check` in
//! docs/zone-pipeline.md. Run it with `just zone-check <shape file>`. It fails on a route across
//! blocked land or a place with nothing in view, and reports everything else for a person.

use std::process::ExitCode;
use world::{CheckRules, Zone, ZoneReport, ZoneShape, check_zone};

/// The targets in docs/world/bible.md, at the speed of a player on foot.
const RULES: CheckRules = CheckRules {
    eye_height: 1.6,
    speed: 6.4,
    pixels_per_meter: 869.0,
    readable_pixels: 35.0,
    sight_step: 10.0,
    route_step: 100.0,
    area_step: 25.0,
};
const LONGEST_NOTICE_GAP_SECS: f32 = 90.0;
const BLOCKED_SHARE: std::ops::RangeInclusive<f32> = 0.4..=0.6;

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: zone_check <shape file>");
        return ExitCode::FAILURE;
    };
    let text = std::fs::read_to_string(&path).expect("the shape file can be read");
    let shape = match ZoneShape::parse(&text) {
        Ok(shape) => shape,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let report = check_zone(&Zone::new(shape, Vec::new()), &RULES);
    print_report(&report);

    let crossings = report.routes.iter().any(|r| !r.crosses_blocked.is_empty());
    if crossings || report.dead_ends().next().is_some() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn print_report(report: &ZoneReport) {
    println!("Routes");
    for route in &report.routes {
        println!(
            "  {}: {:.1} km, {:.1} min, longest gap {:.0} s{}",
            route.name,
            route.meters / 1_000.0,
            route.minutes,
            route.longest_gap_secs,
            miss(route.longest_gap_secs > LONGEST_NOTICE_GAP_SECS),
        );
        for (from, to) in &route.crosses_blocked {
            println!("    crosses blocked land between {from} and {to}");
        }
    }

    println!("Sight lines");
    for place in &report.places {
        let sees: Vec<String> = place
            .sees
            .iter()
            .map(|seen| format!("{} ({:.0} px)", seen.landmark, seen.pixels))
            .collect();
        println!("  {}: {}", place.name, sees.join(", "));
    }
    for place in report.dead_ends() {
        println!("  dead end: {place}");
    }

    let share = report.blocked_share;
    println!(
        "Blocked share: {:.1}%{}",
        share * 100.0,
        miss(!BLOCKED_SHARE.contains(&share))
    );
}

fn miss(missed: bool) -> &'static str {
    if missed { "  MISS" } else { "" }
}

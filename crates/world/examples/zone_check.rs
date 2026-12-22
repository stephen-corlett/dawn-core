//! Measures a zone against the world bible and prints what it finds. This is `zone-check` in
//! docs/zone-pipeline.md. Run it with `just zone-check <shape file>`. It fails on a route across
//! blocked land, a place with nothing in view, or a site that crowds a place, cuts a sight line, or
//! can't be reached. It reports everything else for a person.

use std::process::ExitCode;
use world::{CheckRules, SiteKind, ZoneReport, check_zone, load_zone};

/// The targets in docs/world/bible.md, at the speed of a player on foot.
const RULES: CheckRules = CheckRules {
    eye_height: 1.6,
    speed: 6.4,
    pixels_per_meter: 869.0,
    readable_pixels: 35.0,
    sight_step: 10.0,
    // Near enough that a vignette, which only reads from close by, isn't walked past unseen.
    route_step: 20.0,
    area_step: 25.0,
    // Past the real game's camera, which sits 6.5 m behind a player. See zone_view.rs.
    place_clearance: 8.0,
    // "Forest is enclosed" in the bible, which is about how far the forest's own fog lets a player
    // see.
    wood_sight: 85.0,
    // Just past the edges of the screen, which shows about 45 degrees either way.
    glance: 1.05,
};
const LONGEST_NOTICE_GAP_SECS: f32 = 90.0;
const LONGEST_SITE_GAP_SECS: f32 = 300.0;
/// "Always a next thing" in the bible, with room for a bend in the road or a dip in the ground.
const LONGEST_EMPTY_SECS: f32 = 20.0;
const STORIED_SHARE: f32 = 0.9;
/// How many of the emptiest spots are worth printing.
const SPOTS_TO_PRINT: usize = 6;
const BLOCKED_SHARE: std::ops::RangeInclusive<f32> = 0.4..=0.6;
/// The most a zone of about 25 minutes holds. These are ceilings, and not targets to fill.
const MOST_SITES: usize = 16;
const MOST_VIGNETTES: usize = 50;

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: zone_check <shape file>");
        return ExitCode::FAILURE;
    };
    let zone = match load_zone(&path) {
        Ok(zone) => zone,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let report = check_zone(&zone, &RULES);
    print_report(&report);

    let crossings = report.routes.iter().any(|r| !r.crosses_blocked.is_empty());
    let bad_site = report.sites.iter().any(|site| !site.is_clear());
    if crossings || bad_site || report.dead_ends().next().is_some() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn print_report(report: &ZoneReport) {
    println!("Routes");
    for route in &report.routes {
        println!(
            "  {}: {:.1} km, {:.1} min, longest gap {:.0} s from {:.0}, {:.0}{}, between sites {:.0} s{}",
            route.name,
            route.meters / 1_000.0,
            route.minutes,
            route.longest_gap_secs,
            route.longest_gap_from.x,
            route.longest_gap_from.y,
            miss(route.longest_gap_secs > LONGEST_NOTICE_GAP_SECS),
            route.longest_site_gap_secs,
            miss(route.longest_site_gap_secs > LONGEST_SITE_GAP_SECS),
        );
        println!(
            "    nothing ahead for {:.0} s from {:.0}, {:.0}{}",
            route.longest_empty_secs,
            route.longest_empty_from.x,
            route.longest_empty_from.y,
            miss(route.longest_empty_secs > LONGEST_EMPTY_SECS),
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
            .map(|seen| format!("{} ({:.0} px)", seen.sight, seen.pixels))
            .collect();
        println!("  {}: {}", place.name, sees.join(", "));
    }
    for place in report.dead_ends() {
        println!("  dead end: {place}");
    }

    let count = |kind| report.sites.iter().filter(|s| s.kind == kind).count();
    let (sites, vignettes) = (count(SiteKind::Site), count(SiteKind::Vignette));
    println!(
        "Sites: {sites}{}, vignettes: {vignettes}{}, waymarks: {}",
        miss(sites > MOST_SITES),
        miss(vignettes > MOST_VIGNETTES),
        count(SiteKind::Waymark),
    );
    for site in &report.sites {
        println!(
            "  {}: {:.0} px from where it's first seen",
            site.name, site.lure_pixels
        );
        for place in &site.crowds {
            println!("    stands too close to {place}");
        }
        for (place, sight) in &site.hides {
            println!("    cuts the view of {sight} from {place}");
        }
        if site.on_blocked {
            println!("    stands on blocked land");
        }
    }

    println!(
        "Open ground with a site, sign, or smoke in view: {:.1}%{}",
        report.storied_share * 100.0,
        miss(report.storied_share < STORIED_SHARE)
    );
    for spot in report.empty_spots.iter().take(SPOTS_TO_PRINT) {
        println!(
            "  nothing in view around {:.0}, {:.0}, {:.0} m deep",
            spot.at.x, spot.at.y, spot.depth
        );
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

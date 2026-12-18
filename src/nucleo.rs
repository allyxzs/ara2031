//! Sidewalk delivery robot route planner core.
use crate::json;

pub const DEMO_INPUT: &str = "{\"robot\": {\"speed_kmh\": 5.5, \"battery_pct\": 88, \"payload_kg\": 9}, \"segments\": [{\"name\": \"Bakery block\", \"distance_m\": 180, \"width_m\": 2.4, \"slope_pct\": 2, \"crossings\": 1, \"ramp\": true, \"pedestrians_per_hour\": 140}, {\"name\": \"Market front\", \"distance_m\": 260, \"width_m\": 1.4, \"slope_pct\": 3, \"crossings\": 2, \"ramp\": true, \"pedestrians_per_hour\": 420}, {\"name\": \"Old stairs corner\", \"distance_m\": 120, \"width_m\": 0.9, \"slope_pct\": 9, \"crossings\": 1, \"ramp\": false, \"pedestrians_per_hour\": 90}, {\"name\": \"Park edge\", \"distance_m\": 340, \"width_m\": 3.0, \"slope_pct\": 1, \"crossings\": 0, \"ramp\": true, \"pedestrians_per_hour\": 200}, {\"name\": \"Clinic door\", \"distance_m\": 150, \"width_m\": 1.8, \"slope_pct\": 4, \"crossings\": 1, \"ramp\": true, \"pedestrians_per_hour\": 260}]}";

#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub score: f64,
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct Result {
    pub metrics: Vec<(String, f64)>,
    pub items: Vec<Item>,
    pub notes: Vec<String>,
}

impl Result {
    pub fn metric(&self, key: &str) -> Option<f64> {
        self.metrics.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
    }
    pub fn to_json(&self) -> String {
        let metrics: Vec<String> = self.metrics.iter()
            .map(|(k, v)| format!("\"{}\":{:.2}", k, v)).collect();
        let items: Vec<String> = self.items.iter().map(|it| format!(
            "{{\"name\":\"{}\",\"score\":{:.2},\"status\":\"{}\",\"detail\":\"{}\"}}",
            json::escape(&it.name), it.score, it.status, json::escape(&it.detail))).collect();
        let notes: Vec<String> = self.notes.iter()
            .map(|n| format!("\"{}\"", json::escape(n))).collect();
        format!("{{\"agent\":\"ara2031\",\"reference_date\":\"2026-12-18\",\"metrics\":{{{}}},\"items\":[{}],\"notes\":[{}]}}",
            metrics.join(","), items.join(","), notes.join(","))
    }
}

fn r2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }
fn status_of(score: f64) -> &'static str {
    if score >= 70.0 { "good" } else if score >= 45.0 { "watch" } else { "critical" }
}

pub fn analyze(input: &str) -> std::result::Result<Result, String> {
    let speed = json::field_num(input, "speed_kmh").ok_or("missing robot.speed_kmh")?;
    let battery = json::field_num(input, "battery_pct").ok_or("missing robot.battery_pct")?;
    let payload = json::field_num(input, "payload_kg").unwrap_or(0.0);
    if speed <= 0.0 || speed > 15.0 || !(0.0..=100.0).contains(&battery) || payload < 0.0 {
        return Err("robot values out of range (speed 0-15 km/h, battery 0-100)".into());
    }
    let segments = json::array_objects(input, "segments");
    if segments.is_empty() {
        return Err("segments must not be empty".into());
    }
    let speed_ms = speed / 3.6;
    let mut items = Vec::new();
    let (mut distance, mut seconds, mut courtesy, mut blockers, mut weighted) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for seg in &segments {
        let name = json::field_str(seg, "name").ok_or("segment without name")?;
        let dist = json::field_num(seg, "distance_m").ok_or("missing distance_m")?;
        let width = json::field_num(seg, "width_m").ok_or("missing width_m")?;
        let slope = json::field_num(seg, "slope_pct").unwrap_or(0.0);
        let crossings = json::field_num(seg, "crossings").unwrap_or(0.0);
        let ramp = json::field_bool(seg, "ramp").unwrap_or(false);
        let peds = json::field_num(seg, "pedestrians_per_hour").unwrap_or(0.0);
        if dist <= 0.0 || width <= 0.0 || slope < 0.0 || crossings < 0.0 || peds < 0.0 {
            return Err(format!("invalid segment {name}"));
        }
        // Courtesy: yield once per crossing plus once per ~150 pedestrians/h.
        let yields = crossings + (peds / 150.0).floor();
        let seg_seconds = dist / speed_ms + crossings * 25.0 + yields * 8.0;
        let mut score: f64 = 100.0;
        let mut flags: Vec<String> = Vec::new();
        if width < 1.2 { score -= 30.0; flags.push(format!("narrow {width:.1} m")); }
        else if width < 1.8 { score -= 12.0; flags.push(format!("tight {width:.1} m")); }
        if slope > 8.0 { score -= 28.0; flags.push(format!("steep {slope:.0}%")); }
        else if slope > 5.0 { score -= 12.0; flags.push(format!("slope {slope:.0}%")); }
        if crossings > 0.0 && !ramp {
            score -= 34.0; blockers += 1.0; flags.push("crossing without curb ramp (BLOCKER)".into());
        }
        if peds > 350.0 { score -= 14.0; flags.push("crowded".into()); }
        let score = score.clamp(0.0, 100.0);
        distance += dist; seconds += seg_seconds; courtesy += yields; weighted += score * dist;
        items.push(Item {
            name, score: r2(score), status: status_of(score).to_string(),
            detail: format!("{dist:.0} m · width {width:.1} m · slope {slope:.0}% · {crossings:.0} crossing(s), ramp {} · {yields:.0} courtesy yield(s) · {:.1} min{}",
                if ramp { "yes" } else { "no" }, seg_seconds / 60.0,
                if flags.is_empty() { String::new() } else { format!(" · {}", flags.join(", ")) }),
        });
    }
    items.sort_by(|a, b| a.score.partial_cmp(&b.score).unwrap());
    let energy = distance / 1000.0 * (4.0 + payload * 0.25);
    let battery_after = battery - energy;
    Ok(Result {
        metrics: vec![
            ("distance_m".into(), r2(distance)),
            ("eta_min".into(), r2(seconds / 60.0)),
            ("battery_after_pct".into(), r2(battery_after)),
            ("courtesy_stops".into(), courtesy),
            ("blockers".into(), blockers),
            ("route_score".into(), r2(weighted / distance)),
        ],
        items,
        notes: vec![
            format!("Battery use {energy:.1} points for {distance:.0} m with {payload:.0} kg payload."),
            "ETA adds 25 s per crossing and 8 s per courtesy yield; segment data is yours to verify on site.".into(),
        ],
    })
}

pub fn demo() -> Result {
    analyze(DEMO_INPUT).expect("demo input is valid")
}

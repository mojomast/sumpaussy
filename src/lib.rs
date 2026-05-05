use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Green,
    Yellow,
    Red,
    RouteAway,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PumpCurvePoint {
    pub head_ft: f64,
    pub flow_gph: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PitMeasurement {
    pub shape: String,
    pub diameter_in: Option<f64>,
    pub length_in: Option<f64>,
    pub width_in: Option<f64>,
    pub pump_on_height_in: f64,
    pub pump_off_height_in: f64,
    pub floor_risk_height_in: f64,
    pub approximate: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DischargePath {
    pub vertical_lift_ft: f64,
    pub pipe_run_ft: f64,
    pub pipe_diameter_in: f64,
    pub elbows_count: u32,
    pub check_valve_present: bool,
    pub outlet_distance_ft: f64,
    pub slopes_back: bool,
    pub window_well_or_septic_or_neighbor: bool,
    pub freeze_or_clog_risk: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupStatus {
    pub alarm_present: bool,
    pub battery_backup: bool,
    pub generator_plan: bool,
    pub battery_age_years: Option<f64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaterTest {
    pub fill_volume_gal: f64,
    pub time_to_on_sec: f64,
    pub run_time_sec: f64,
    pub backflow_observed_gal: f64,
    pub cycle_interval_sec: Option<f64>,
    pub outlet_observed: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RouteAwayFlags {
    pub sewage_or_unknown_system: bool,
    pub active_flooding_near_electricity: bool,
    pub damaged_cord_or_burning_smell: bool,
    pub repeated_breaker_trip: bool,
    pub structural_wall_movement: bool,
    pub mold_or_respiratory_concern: bool,
    pub radon_or_municipal_uncertainty: bool,
    pub unsafe_access: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SumpInput {
    pub property_label: String,
    pub user_role: String,
    pub sump_type: String,
    pub pump_count: u32,
    pub route_away: RouteAwayFlags,
    pub pit: PitMeasurement,
    pub curve: Vec<PumpCurvePoint>,
    pub discharge: DischargePath,
    pub backup: BackupStatus,
    pub water_test: Option<WaterTest>,
    pub expected_inflow_gph: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadinessCard {
    pub title: String,
    pub severity: Severity,
    pub status: String,
    pub evidence: Vec<String>,
    pub next_action: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SumpReport {
    pub property_label: String,
    pub route_away: bool,
    pub route_away_reasons: Vec<String>,
    pub estimated_head_ft: f64,
    pub capacity_at_head_gph: Option<f64>,
    pub usable_buffer_gal: f64,
    pub buffer_minutes_at_inflow: Option<f64>,
    pub overall_severity: Severity,
    pub cards: Vec<ReadinessCard>,
    pub professional_questions: Vec<String>,
    pub disclaimer: String,
}

const GAL_PER_CUBIC_INCH: f64 = 1.0 / 231.0;

pub fn sample_input() -> SumpInput {
    SumpInput {
        property_label: "North basement workshop sump".into(),
        user_role: "homeowner".into(),
        sump_type: "clean groundwater sump".into(),
        pump_count: 1,
        route_away: RouteAwayFlags::default(),
        pit: PitMeasurement {
            shape: "round".into(),
            diameter_in: Some(18.0),
            length_in: None,
            width_in: None,
            pump_on_height_in: 10.0,
            pump_off_height_in: 4.0,
            floor_risk_height_in: 22.0,
            approximate: false,
        },
        curve: vec![
            PumpCurvePoint {
                head_ft: 5.0,
                flow_gph: 3000.0,
            },
            PumpCurvePoint {
                head_ft: 10.0,
                flow_gph: 2400.0,
            },
            PumpCurvePoint {
                head_ft: 15.0,
                flow_gph: 1500.0,
            },
        ],
        discharge: DischargePath {
            vertical_lift_ft: 8.0,
            pipe_run_ft: 26.0,
            pipe_diameter_in: 1.5,
            elbows_count: 3,
            check_valve_present: true,
            outlet_distance_ft: 22.0,
            slopes_back: false,
            window_well_or_septic_or_neighbor: false,
            freeze_or_clog_risk: false,
        },
        backup: BackupStatus {
            alarm_present: true,
            battery_backup: true,
            generator_plan: false,
            battery_age_years: Some(2.0),
        },
        water_test: Some(WaterTest {
            fill_volume_gal: 12.0,
            time_to_on_sec: 55.0,
            run_time_sec: 38.0,
            backflow_observed_gal: 0.2,
            cycle_interval_sec: Some(420.0),
            outlet_observed: true,
        }),
        expected_inflow_gph: 900.0,
    }
}

pub fn route_away_reasons(flags: &RouteAwayFlags) -> Vec<String> {
    let mut r = Vec::new();
    if flags.sewage_or_unknown_system {
        r.push("System may be sewage/ejector/unknown rather than a clean groundwater sump.".into())
    }
    if flags.active_flooding_near_electricity {
        r.push(
            "Active water near energized equipment: leave the area and contact qualified help."
                .into(),
        )
    }
    if flags.damaged_cord_or_burning_smell {
        r.push(
            "Damaged cord, burning smell, or heat at equipment is an electrical route-away.".into(),
        )
    }
    if flags.repeated_breaker_trip {
        r.push("Repeated breaker/GFCI trips need an electrician, not repeated resets.".into())
    }
    if flags.structural_wall_movement {
        r.push("Wall movement or structural concern needs professional assessment.".into())
    }
    if flags.mold_or_respiratory_concern {
        r.push("Mold or respiratory concern needs appropriate professional guidance.".into())
    }
    if flags.radon_or_municipal_uncertainty {
        r.push(
            "Radon-system or municipal-discharge uncertainty should be checked before changes."
                .into(),
        )
    }
    if flags.unsafe_access {
        r.push("Unsafe pit access: do not enter or reach into hazardous water/equipment.".into())
    }
    r
}

pub fn estimated_head(d: &DischargePath) -> f64 {
    let friction = d.pipe_run_ft * 0.025 + d.elbows_count as f64 * 0.35;
    let diameter_penalty = if d.pipe_diameter_in < 1.25 {
        1.5
    } else if d.pipe_diameter_in < 1.5 {
        0.7
    } else {
        0.0
    };
    (d.vertical_lift_ft + friction + diameter_penalty).max(0.0)
}
pub fn interpolate_capacity(points: &[PumpCurvePoint], head_ft: f64) -> Option<f64> {
    if points.is_empty() {
        return None;
    }
    let mut pts = points.to_vec();
    pts.sort_by(|a, b| a.head_ft.partial_cmp(&b.head_ft).unwrap());
    if head_ft < pts[0].head_ft {
        return Some(pts[0].flow_gph * 0.90);
    }
    for pair in pts.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        if head_ft >= a.head_ft && head_ft <= b.head_ft {
            let t = (head_ft - a.head_ft) / (b.head_ft - a.head_ft).max(0.0001);
            return Some((a.flow_gph + (b.flow_gph - a.flow_gph) * t) * 0.90);
        }
    }
    None
}
pub fn pit_buffer_gallons(p: &PitMeasurement) -> f64 {
    let height = (p.floor_risk_height_in - p.pump_on_height_in).max(0.0);
    let area = if p.shape.to_lowercase().contains("rect") {
        p.length_in.unwrap_or(0.0).max(0.0) * p.width_in.unwrap_or(0.0).max(0.0)
    } else {
        let r = p.diameter_in.unwrap_or(0.0).max(0.0) / 2.0;
        std::f64::consts::PI * r * r
    };
    area * height * GAL_PER_CUBIC_INCH
}

pub fn analyze(input: &SumpInput) -> SumpReport {
    let reasons = route_away_reasons(&input.route_away);
    let mut cards = Vec::new();
    let head = estimated_head(&input.discharge);
    let cap = interpolate_capacity(&input.curve, head);
    let buffer = pit_buffer_gallons(&input.pit);
    let buffer_minutes = if input.expected_inflow_gph > 0.0 {
        Some(buffer / input.expected_inflow_gph * 60.0)
    } else {
        None
    };
    if !reasons.is_empty() {
        cards.push(ReadinessCard{title:"Route-away gate".into(), severity:Severity::RouteAway, status:"Do not use this worksheet for DIY scoring until route-away conditions are resolved.".into(), evidence:reasons.clone(), next_action:"Contact the appropriate plumber, electrician, municipal/code official, insurer, or emergency service; do not enter floodwater or alter sealed systems.".into()});
        return report(
            input,
            true,
            reasons,
            head,
            cap,
            buffer,
            buffer_minutes,
            Severity::RouteAway,
            cards,
        );
    }
    match cap { Some(flow) if flow>=input.expected_inflow_gph*1.5=>cards.push(card("Capacity at estimated head",Severity::Green,"Published pump-curve points suggest useful margin at this estimated head.",vec![format!("Estimated head {:.1} ft; conservative capacity {:.0} gph; scenario inflow {:.0} gph.",head,flow,input.expected_inflow_gph)],"Keep the curve label/source with the export packet and retest before storm season.")), Some(flow) if flow>=input.expected_inflow_gph=>cards.push(card("Capacity at estimated head",Severity::Yellow,"Capacity may meet the scenario but margin is thin.",vec![format!("Conservative capacity {:.0} gph vs inflow {:.0} gph.",flow,input.expected_inflow_gph)],"Ask a plumber whether the pump, pipe, and discharge route fit local storm loads.")), Some(flow)=>cards.push(card("Capacity at estimated head",Severity::Red,"Capacity appears below the selected inflow scenario.",vec![format!("Conservative capacity {:.0} gph is below {:.0} gph inflow.",flow,input.expected_inflow_gph)],"Plan professional review before relying on this pump during heavy rain.")), None=>cards.push(card("Capacity at estimated head",Severity::Yellow,"Capacity is unknown at the estimated head.",vec![format!("No pump-curve point brackets {:.1} ft of head.",head)],"Find the model curve or ask a plumber to identify tested capacity; unknown is not a pass.")) }
    let bm = buffer_minutes.unwrap_or(0.0);
    cards.push(card(
        "Pit buffer",
        if bm >= 15.0 {
            Severity::Green
        } else if bm >= 5.0 {
            Severity::Yellow
        } else {
            Severity::Red
        },
        &format!(
            "Usable buffer is {:.1} gallons ({:.1} minutes at selected inflow).",
            buffer, bm
        ),
        vec![
            format!(
                "Floor-risk height {:.1} in minus pump-on height {:.1} in.",
                input.pit.floor_risk_height_in, input.pit.pump_on_height_in
            ),
            if input.pit.approximate {
                "Dimensions marked approximate; downgrade confidence.".into()
            } else {
                "Dimensions marked measured.".into()
            },
        ],
        "Mark the pit and repeat measurements if float settings change.",
    ));
    let spread = (input.pit.pump_on_height_in - input.pit.pump_off_height_in).abs();
    let mut ssev = if spread < 3.0 {
        Severity::Red
    } else if spread < 6.0 {
        Severity::Yellow
    } else {
        Severity::Green
    };
    let mut ev = vec![format!("Float on/off spread is {:.1} inches.", spread)];
    if let Some(t) = &input.water_test {
        if t.backflow_observed_gal > 1.0 {
            ssev = Severity::Red;
            ev.push(format!(
                "Observed {:.1} gal backflow after shutoff.",
                t.backflow_observed_gal
            ))
        }
        if let Some(interval) = t.cycle_interval_sec {
            if interval < 180.0 {
                ssev = Severity::Red;
                ev.push(format!(
                    "Cycle interval {:.0}s suggests rapid cycling.",
                    interval
                ))
            }
        }
        if !t.outlet_observed {
            ev.push("Outlet was not observed during the test.".into())
        }
    }
    if !input.discharge.check_valve_present && ssev < Severity::Red {
        ssev = Severity::Yellow;
        ev.push("No check valve was recorded.".into())
    }
    cards.push(card("Float/check-valve behavior",ssev,"Switch spread, backflow, and cycle timing checked.",ev,"If backflow or short cycling repeats, ask a plumber to inspect check valve and float clearance."));
    let mut dsev = Severity::Green;
    let mut de = vec![format!(
        "Outlet distance {:.1} ft from foundation.",
        input.discharge.outlet_distance_ft
    )];
    if input.discharge.outlet_distance_ft < 4.0 {
        dsev = Severity::Red;
        de.push("Outlet is under the 4 ft minimum noted by extension guidance.".into())
    } else if input.discharge.outlet_distance_ft < 20.0 {
        dsev = Severity::Yellow;
        de.push("Outlet is below the 20 ft preferred distance cited by extension guidance.".into())
    }
    if input.discharge.slopes_back {
        dsev = Severity::Red;
        de.push("Route slopes back toward the house.".into())
    }
    if input.discharge.window_well_or_septic_or_neighbor {
        dsev = Severity::Red;
        de.push("Discharge points toward a window well, septic field, or neighbor lot.".into())
    }
    if input.discharge.freeze_or_clog_risk && dsev == Severity::Green {
        dsev = Severity::Yellow;
        de.push("Freeze/clog risk present.".into())
    }
    cards.push(card("Discharge route",dsev,"Outlet distance, slope, and destination checked.",de,"Follow municipal rules and route water away from the foundation without creating neighbor or icing hazards."));
    let bsev = if input.backup.alarm_present
        && (input.backup.battery_backup || input.backup.generator_plan)
        && input.backup.battery_age_years.unwrap_or(0.0) <= 4.0
    {
        Severity::Green
    } else if input.backup.alarm_present
        || input.backup.battery_backup
        || input.backup.generator_plan
    {
        Severity::Yellow
    } else {
        Severity::Red
    };
    cards.push(card(
        "Backup and alarm",
        bsev,
        "Power-contingency and alarm status recorded.",
        vec![format!(
            "Alarm: {}; battery: {}; generator plan: {}; battery age: {:?} years.",
            input.backup.alarm_present,
            input.backup.battery_backup,
            input.backup.generator_plan,
            input.backup.battery_age_years
        )],
        "Test alarms and backup power on a safe schedule; do not bypass electrical codes.",
    ));
    let overall = worst(&cards);
    report(
        input,
        false,
        vec![],
        head,
        cap,
        buffer,
        buffer_minutes,
        overall,
        cards,
    )
}
fn card(
    t: &str,
    severity: Severity,
    status: &str,
    evidence: Vec<String>,
    next: &str,
) -> ReadinessCard {
    ReadinessCard {
        title: t.into(),
        severity,
        status: status.into(),
        evidence,
        next_action: next.into(),
    }
}
fn report(
    input: &SumpInput,
    route_away: bool,
    reasons: Vec<String>,
    head: f64,
    cap: Option<f64>,
    buffer: f64,
    bm: Option<f64>,
    overall: Severity,
    cards: Vec<ReadinessCard>,
) -> SumpReport {
    SumpReport {
        property_label: input.property_label.clone(),
        route_away,
        route_away_reasons: reasons,
        estimated_head_ft: round1(head),
        capacity_at_head_gph: cap.map(round0),
        usable_buffer_gal: round1(buffer),
        buffer_minutes_at_inflow: bm.map(round1),
        overall_severity: overall,
        cards,
        professional_questions: default_questions(),
        disclaimer: disclaimer(),
    }
}
fn worst(cards: &[ReadinessCard]) -> Severity {
    if cards.iter().any(|c| c.severity == Severity::RouteAway) {
        Severity::RouteAway
    } else if cards.iter().any(|c| c.severity == Severity::Red) {
        Severity::Red
    } else if cards.iter().any(|c| c.severity == Severity::Yellow) {
        Severity::Yellow
    } else {
        Severity::Green
    }
}
fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}
fn round0(x: f64) -> f64 {
    x.round()
}
fn disclaimer() -> String {
    "Sumpa is a conservative readiness worksheet, not a flood guarantee, plumbing license, electrical repair guide, code-compliance certificate, sewage/radon system instruction, insurance score, or emergency service. Route-away conditions should be handled by qualified local professionals.".into()
}
fn default_questions() -> Vec<String> {
    vec![
        "What pump capacity is expected at the measured total dynamic head?".into(),
        "Is the check valve correctly installed and functioning without backflow?".into(),
        "Does the discharge route comply with local rules and send water away from the foundation?"
            .into(),
        "What is the safe plan if power fails during heavy rain?".into(),
    ]
}
pub fn render_markdown(input: &SumpInput, report: &SumpReport) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# Sumpa Storm-Readiness Packet: {}\n\n",
        report.property_label
    ));
    out.push_str(&format!("**Overall:** {:?}\n\n", report.overall_severity));
    out.push_str(&format!(
        "Estimated head: {:.1} ft; capacity: {}; pit buffer: {:.1} gal; buffer minutes: {}.\n\n",
        report.estimated_head_ft,
        report
            .capacity_at_head_gph
            .map(|v| format!("{:.0} gph", v))
            .unwrap_or_else(|| "unknown".into()),
        report.usable_buffer_gal,
        report
            .buffer_minutes_at_inflow
            .map(|v| format!("{:.1}", v))
            .unwrap_or_else(|| "unknown".into())
    ));
    if report.route_away {
        out.push_str("## Route-away reasons\n");
        for r in &report.route_away_reasons {
            out.push_str(&format!("- {}\n", r));
        }
        out.push('\n');
    }
    out.push_str("## Readiness cards\n");
    for c in &report.cards {
        out.push_str(&format!(
            "### {} — {:?}\n{}\n\nEvidence:\n",
            c.title, c.severity, c.status
        ));
        for e in &c.evidence {
            out.push_str(&format!("- {}\n", e));
        }
        out.push_str(&format!("Next action: {}\n\n", c.next_action));
    }
    out.push_str("## Professional questions\n");
    for q in &report.professional_questions {
        out.push_str(&format!("- {}\n", q));
    }
    out.push_str("\n## Factual input summary\n");
    out.push_str(&format!(
        "Role: {}; sump type: {}; pump count: {}; expected inflow: {:.0} gph.\n",
        input.user_role, input.sump_type, input.pump_count, input.expected_inflow_gph
    ));
    out.push_str(&format!("\n> {}\n", report.disclaimer));
    out
}

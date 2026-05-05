use sumpa::*;
#[test]
fn round_pit_buffer_matches_geometry() {
    let pit = PitMeasurement {
        shape: "round".into(),
        diameter_in: Some(18.0),
        length_in: None,
        width_in: None,
        pump_on_height_in: 10.0,
        pump_off_height_in: 4.0,
        floor_risk_height_in: 22.0,
        approximate: false,
    };
    let gal = pit_buffer_gallons(&pit);
    assert!(gal > 13.0 && gal < 14.0);
}
#[test]
fn rectangular_pit_buffer_works() {
    let pit = PitMeasurement {
        shape: "rectangular".into(),
        diameter_in: None,
        length_in: Some(24.0),
        width_in: Some(18.0),
        pump_on_height_in: 8.0,
        pump_off_height_in: 3.0,
        floor_risk_height_in: 20.0,
        approximate: true,
    };
    assert!((pit_buffer_gallons(&pit) - 22.44).abs() < 0.2);
}
#[test]
fn estimated_head_includes_run_elbows_and_diameter() {
    let d = DischargePath {
        vertical_lift_ft: 8.0,
        pipe_run_ft: 40.0,
        pipe_diameter_in: 1.0,
        elbows_count: 4,
        check_valve_present: true,
        outlet_distance_ft: 20.0,
        slopes_back: false,
        window_well_or_septic_or_neighbor: false,
        freeze_or_clog_risk: false,
    };
    assert!(estimated_head(&d) > 11.0);
}
#[test]
fn interpolation_is_conservative() {
    let pts = vec![
        PumpCurvePoint {
            head_ft: 5.0,
            flow_gph: 3000.0,
        },
        PumpCurvePoint {
            head_ft: 15.0,
            flow_gph: 1000.0,
        },
    ];
    assert_eq!(interpolate_capacity(&pts, 10.0).unwrap(), 1800.0);
}
#[test]
fn capacity_unknown_beyond_curve() {
    let pts = vec![
        PumpCurvePoint {
            head_ft: 5.0,
            flow_gph: 3000.0,
        },
        PumpCurvePoint {
            head_ft: 10.0,
            flow_gph: 2000.0,
        },
    ];
    assert!(interpolate_capacity(&pts, 16.0).is_none());
}
#[test]
fn route_away_suppresses_readiness_scoring() {
    let mut input = sample_input();
    input.route_away.active_flooding_near_electricity = true;
    let report = analyze(&input);
    assert!(report.route_away);
    assert_eq!(report.overall_severity, Severity::RouteAway);
    assert!(report.cards[0].next_action.contains("Contact"));
}
#[test]
fn missing_curve_is_unknown_not_pass() {
    let mut input = sample_input();
    input.curve.clear();
    let report = analyze(&input);
    assert!(report.capacity_at_head_gph.is_none());
    assert!(report
        .cards
        .iter()
        .any(|c| c.title.contains("Capacity") && c.severity == Severity::Yellow));
}
#[test]
fn discharge_too_close_is_red() {
    let mut input = sample_input();
    input.discharge.outlet_distance_ft = 2.0;
    let report = analyze(&input);
    assert!(report
        .cards
        .iter()
        .any(|c| c.title == "Discharge route" && c.severity == Severity::Red));
}
#[test]
fn backflow_warns() {
    let mut input = sample_input();
    input.water_test.as_mut().unwrap().backflow_observed_gal = 2.5;
    let report = analyze(&input);
    assert!(report
        .cards
        .iter()
        .any(|c| c.title.contains("Float") && c.severity == Severity::Red));
}
#[test]
fn thin_float_spread_is_red() {
    let mut input = sample_input();
    input.pit.pump_off_height_in = 8.5;
    let report = analyze(&input);
    assert!(report
        .cards
        .iter()
        .any(|c| c.title.contains("Float") && c.severity == Severity::Red));
}
#[test]
fn no_backup_or_alarm_is_red() {
    let mut input = sample_input();
    input.backup.alarm_present = false;
    input.backup.battery_backup = false;
    let report = analyze(&input);
    assert!(report
        .cards
        .iter()
        .any(|c| c.title.contains("Backup") && c.severity == Severity::Red));
}
#[test]
fn markdown_export_contains_professional_packet_sections() {
    let input = sample_input();
    let report = analyze(&input);
    let md = render_markdown(&input, &report);
    assert!(md.contains("Professional questions"));
    assert!(md.contains("not a flood guarantee"));
    assert!(md.contains("Readiness cards"));
}
#[test]
fn sample_has_non_route_readiness_cards() {
    let report = analyze(&sample_input());
    assert!(!report.route_away);
    assert!(report.cards.len() >= 5);
    assert!(report.usable_buffer_gal > 10.0);
}

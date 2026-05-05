use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use std::{env, net::SocketAddr};
use sumpa::{analyze, render_markdown, sample_input, SumpInput};
#[derive(Clone)]
struct AppState;
#[tokio::main]
async fn main() {
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(9879);
    let app = app();
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!("Sumpa listening on http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind server");
    axum::serve(listener, app).await.expect("serve app");
}
pub fn app() -> Router {
    Router::new()
        .route("/", get(index))
        .route("/api/health", get(health))
        .route("/api/sample", get(sample))
        .route("/api/analyze", post(analyze_route))
        .route("/api/export", post(export_route))
        .with_state(AppState)
}
async fn health() -> impl IntoResponse {
    Json(serde_json::json!({"ok":true,"service":"sumpa"}))
}
async fn sample() -> impl IntoResponse {
    Json(sample_input())
}
async fn analyze_route(
    State(_): State<AppState>,
    Json(input): Json<SumpInput>,
) -> impl IntoResponse {
    Json(analyze(&input))
}
async fn export_route(Json(input): Json<SumpInput>) -> impl IntoResponse {
    let report = analyze(&input);
    (
        StatusCode::OK,
        [("content-type", "text/markdown; charset=utf-8")],
        render_markdown(&input, &report),
    )
}
async fn index() -> Html<&'static str> {
    Html(INDEX)
}
const INDEX: &str = r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Sumpa</title><style>body{font-family:system-ui,sans-serif;background:#09131f;color:#e5f7ff;margin:0}main{max-width:1100px;margin:auto;padding:24px}.hero,.panel{background:#0d1b2b;border:1px solid #274761;border-radius:18px;padding:18px;margin:14px 0}.grid{display:grid;grid-template-columns:1fr 1fr;gap:14px}.cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:12px}.card{border:1px solid #31506c;border-radius:14px;padding:12px;background:#102538}.Green{border-color:#22c55e}.Yellow{border-color:#eab308}.Red{border-color:#ef4444}.RouteAway{border-color:#f97316}input{width:100%;box-sizing:border-box;background:#06111d;color:#e5f7ff;border:1px solid #31506c;border-radius:8px;padding:8px}button{background:#38bdf8;color:#03111d;border:0;border-radius:999px;padding:10px 15px;font-weight:800}.metric{font-size:1.6rem;font-weight:900}</style></head><body><main><section class="hero"><h1>Sumpa</h1><p>Basement sump pump readiness from pump curves, pit buffer, discharge routing, and backup power. Local worksheet — not a flood guarantee.</p><button onclick="loadSample()">Load sample</button> <button onclick="analyzeNow()">Analyze</button> <button onclick="exportPacket()">Export packet</button></section><div class="grid"><section class="panel"><h2>Measurements</h2><label>Property<input id="property_label" value="North basement workshop sump"></label><label>Expected inflow gph<input id="expected_inflow_gph" type="number" value="900"></label><label>Pit diameter in<input id="diameter_in" type="number" value="18"></label><label>Pump-on height in<input id="pump_on_height_in" type="number" value="10"></label><label>Floor-risk height in<input id="floor_risk_height_in" type="number" value="22"></label><label>Vertical lift ft<input id="vertical_lift_ft" type="number" value="8"></label><label>Pipe run ft<input id="pipe_run_ft" type="number" value="26"></label><label>Outlet distance ft<input id="outlet_distance_ft" type="number" value="22"></label><label><input id="check_valve_present" type="checkbox" checked style="width:auto"> Check valve present</label><label><input id="route_away" type="checkbox" style="width:auto"> Route-away flag present</label></section><section class="panel"><h2>Metrics</h2><div id="metrics"></div></section></div><section class="panel"><h2>Readiness cards</h2><div id="cards" class="cards"></div></section></main><script>let current=null;function v(id){return document.getElementById(id).value}function n(id){return Number(v(id))}function c(id){return document.getElementById(id).checked}function formInput(){return{property_label:v('property_label'),user_role:'homeowner',sump_type:'clean groundwater sump',pump_count:1,route_away:{sewage_or_unknown_system:c('route_away'),active_flooding_near_electricity:false,damaged_cord_or_burning_smell:false,repeated_breaker_trip:false,structural_wall_movement:false,mold_or_respiratory_concern:false,radon_or_municipal_uncertainty:false,unsafe_access:false},pit:{shape:'round',diameter_in:n('diameter_in'),length_in:null,width_in:null,pump_on_height_in:n('pump_on_height_in'),pump_off_height_in:4,floor_risk_height_in:n('floor_risk_height_in'),approximate:false},curve:[{head_ft:5,flow_gph:3000},{head_ft:10,flow_gph:2400},{head_ft:15,flow_gph:1500}],discharge:{vertical_lift_ft:n('vertical_lift_ft'),pipe_run_ft:n('pipe_run_ft'),pipe_diameter_in:1.5,elbows_count:3,check_valve_present:c('check_valve_present'),outlet_distance_ft:n('outlet_distance_ft'),slopes_back:false,window_well_or_septic_or_neighbor:false,freeze_or_clog_risk:false},backup:{alarm_present:true,battery_backup:true,generator_plan:false,battery_age_years:2},water_test:{fill_volume_gal:12,time_to_on_sec:55,run_time_sec:38,backflow_observed_gal:.2,cycle_interval_sec:420,outlet_observed:true},expected_inflow_gph:n('expected_inflow_gph')}}async function loadSample(){current=await(await fetch('/api/sample')).json();property_label.value=current.property_label;expected_inflow_gph.value=current.expected_inflow_gph;diameter_in.value=current.pit.diameter_in;pump_on_height_in.value=current.pit.pump_on_height_in;floor_risk_height_in.value=current.pit.floor_risk_height_in;vertical_lift_ft.value=current.discharge.vertical_lift_ft;pipe_run_ft.value=current.discharge.pipe_run_ft;outlet_distance_ft.value=current.discharge.outlet_distance_ft;check_valve_present.checked=current.discharge.check_valve_present;await analyze(current)}async function analyzeNow(){await analyze(formInput())}async function analyze(input){current=input;const r=await(await fetch('/api/analyze',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(input)})).json();metrics.innerHTML=`<p><span class="metric">${r.estimated_head_ft}</span> ft head</p><p><span class="metric">${r.usable_buffer_gal}</span> gal buffer</p><p><span class="metric">${r.capacity_at_head_gph??'unknown'}</span> gph capacity</p><p><b>Overall:</b> ${r.overall_severity}</p>`;cards.innerHTML=r.cards.map(card=>`<article class="card ${card.severity}"><h3>${card.title}</h3><b>${card.severity}</b><p>${card.status}</p><ul>${card.evidence.map(e=>`<li>${e}</li>`).join('')}</ul><p><b>Next:</b> ${card.next_action}</p></article>`).join('')+`<article class="card"><h3>Boundary</h3><p>${r.disclaimer}</p></article>`}async function exportPacket(){const md=await(await fetch('/api/export',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(current||formInput())})).text();const blob=new Blob([md],{type:'text/markdown'});const a=document.createElement('a');a.href=URL.createObjectURL(blob);a.download='SUMPA-READINESS-PACKET.md';a.click()}loadSample();</script></body></html>"#;

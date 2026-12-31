//! River station data and inclusive alert thresholds for the November 2026 simulation.
use serde::{Deserialize, Serialize};

#[cfg(target_arch = "wasm32")]
mod browser;

#[derive(Serialize, Deserialize)]
pub struct History {
    pub labels: Vec<String>,
    pub values: Vec<f64>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Station {
    pub id: String,
    pub name: String,
    pub location: String,
    pub level: f64,
    pub trend: String,
    pub alert1: f64,
    pub alert2: f64,
    pub alert3: f64,
    pub history: History,
    #[serde(default)]
    pub alert_level: u8,
}
impl Station {
    pub fn classify(&self) -> u8 {
        if self.level >= self.alert3 {
            3
        } else if self.level >= self.alert2 {
            2
        } else if self.level >= self.alert1 {
            1
        } else {
            0
        }
    }
    pub fn card(&self) -> String {
        let level = self.classify();
        let label = [
            "Bình thường",
            "Cảnh báo cấp 1",
            "Cảnh báo cấp 2",
            "Cảnh báo cấp 3 – nguy hiểm",
        ][level as usize];
        let name = escape(&self.name);
        let location = escape(&self.location);
        let trend = escape(&self.trend);
        format!(
            r#"<div class="card station-card lv{level}"><h3>Trạm {name} <small>({location})</small></h3><p class="station-level">{:.2} m</p><p class="station-status status-{level}">{label}<span class="trend-{trend}"></span></p><p class="thresholds">Ngưỡng: Cấp 1 ≥ {:.1} m · Cấp 2 ≥ {:.1} m · Cấp 3 ≥ {:.1} m</p></div>"#,
            self.level, self.alert1, self.alert2, self.alert3
        )
    }
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub river: String,
    pub province: String,
    pub note: String,
    pub updated_at: String,
    pub stations: Vec<Station>,
}

pub fn report() -> Report {
    let mut stations: Vec<Station> = serde_json::from_str(include_str!("../data/stations.json"))
        .expect("valid bundled stations");
    for s in &mut stations {
        s.alert_level = s.classify();
    }
    Report {
        river: "Sông Kôn".into(),
        province: "Bình Định".into(),
        note: "Dữ liệu mô phỏng – cập nhật 09/11/2026".into(),
        updated_at: "09/11/2026 08:00".into(),
        stations,
    }
}

pub fn chart_config(report: &Report) -> serde_json::Value {
    let colors = ["#0b5fa5", "#e8710a", "#1a936f", "#8e44ad", "#d7263d"];
    let datasets:Vec<_>=report.stations.iter().enumerate().map(|(i,s)|{
        let level=match s.classify(){0=>"bình thường".to_owned(),n=>n.to_string()};
        let color=colors[i%colors.len()];
        serde_json::json!({"label":format!("Trạm {} (cấp {level})",s.name),"data":s.history.values,"borderColor":color,"backgroundColor":format!("{color}33"),"tension":0.3,"pointRadius":3,"fill":false})
    }).collect();
    serde_json::json!({"type":"line","data":{"labels":report.stations.first().map(|s|&s.history.labels),"datasets":datasets},
        "options":{"responsive":true,"maintainAspectRatio":false,"plugins":{"legend":{"position":"bottom"},"title":{"display":true,"text":format!("Mực nước sông Kôn (m) – {}",report.note)},"tooltip":{"callbacks":{}}},
        "scales":{"y":{"title":{"display":true,"text":"Mực nước (m)"}},"x":{"title":{"display":true,"text":"Ngày (tháng 11/2026)"}}}}})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thresholds_are_inclusive() {
        let mut s = report().stations.remove(0);
        for (level, expected) in [
            (s.alert1 - 0.01, 0),
            (s.alert1, 1),
            (s.alert2, 2),
            (s.alert3, 3),
        ] {
            s.level = level;
            assert_eq!(s.classify(), expected);
            assert!(s.card().contains(&format!("station-card lv{expected}")));
        }
    }
    #[test]
    fn all_five_series_match_the_final_reading() {
        let r = report();
        assert_eq!(
            r.stations.iter().map(|s| s.alert_level).collect::<Vec<_>>(),
            [2, 1, 2, 1, 0]
        );
        let chart = chart_config(&r);
        assert_eq!(chart["data"]["labels"].as_array().unwrap().len(), 7);
        for (i, s) in r.stations.iter().enumerate() {
            assert_eq!(s.history.values.len(), 7);
            assert_eq!(s.history.values[6], s.level);
            assert_eq!(chart["data"]["datasets"][i]["data"][6], s.level);
        }
    }
}

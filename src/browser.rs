use super::{Report, Station, chart_config};
use js_sys::{JSON, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Element, Response};

#[wasm_bindgen]
extern "C" {
    type Chart;
    #[wasm_bindgen(constructor, catch)]
    fn new(canvas: &Element, config: &JsValue) -> Result<Chart, JsValue>;
}

fn element(id: &str) -> Result<Element, JsValue> {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(id))
        .ok_or_else(|| format!("Thiếu #{id}").into())
}
fn draw(report: &Report) -> Result<(), JsValue> {
    let config = JSON::parse(&chart_config(report).to_string())?;
    let mut callbacks = config.clone();
    for key in ["options", "plugins", "tooltip", "callbacks"] {
        callbacks = Reflect::get(&callbacks, &key.into())?;
    }
    let notes: Vec<_> = report
        .stations
        .iter()
        .map(|s| {
            format!(
                "Ngưỡng cấp 1/2/3: {} / {} / {} m",
                s.alert1, s.alert2, s.alert3
            )
        })
        .collect();
    let tooltip = Closure::<dyn Fn(JsValue) -> String>::new(move |point: JsValue| {
        Reflect::get(&point, &"datasetIndex".into())
            .ok()
            .and_then(|v| v.as_f64())
            .and_then(|index| notes.get(index as usize))
            .cloned()
            .unwrap_or_default()
    });
    Reflect::set(&callbacks, &"afterLabel".into(), tooltip.as_ref())?;
    Chart::new(&element("levelChart")?, &config)?;
    tooltip.forget(); // One chart per document.
    Ok(())
}
async fn load() -> Result<Report, JsValue> {
    let window = web_sys::window().ok_or("Thiếu cửa sổ")?;
    let res = JsFuture::from(window.fetch_with_str("/api/stations"))
        .await?
        .dyn_into::<Response>()?;
    if !res.ok() {
        return Err(res.status_text().into());
    }
    let body = JsFuture::from(res.text()?)
        .await?
        .as_string()
        .ok_or("Thiếu dữ liệu")?;
    serde_json::from_str(&body).map_err(|e| e.to_string().into())
}
#[wasm_bindgen(start)]
pub async fn start() -> Result<(), JsValue> {
    let cards = element("station-cards")?;
    match load().await {
        Ok(report)=>{
            element("data-note")?.set_text_content(Some(&report.note));
            cards.set_inner_html(&report.stations.iter().map(Station::card).collect::<String>());
            if draw(&report).is_err(){element("chart-note")?.set_text_content(Some("Không tải được Chart.js. Bạn vẫn có thể xem các thẻ mực nước."));}
        }
        Err(_)=>cards.set_inner_html(r#"<div class="card"><p>Không tải được dữ liệu. Vui lòng thử lại hoặc gọi Hotline HTK <a href="tel:0396241674">0396241674</a>.</p></div>"#),
    }
    Ok(())
}

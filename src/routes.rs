use super::*;
use binhdinh_flood_warning::*;
use minijinja::{Environment, context};
use std::sync::LazyLock;

static PAGES: LazyLock<Environment<'static>> = LazyLock::new(|| {
    let mut env = Environment::new();
    for (name, source) in [
        ("base.html", include_str!("../templates/base.html")),
        ("index.html", include_str!("../templates/index.html")),
        ("about.html", include_str!("../templates/about.html")),
        ("404.html", include_str!("../templates/404.html")),
        (
            "dashboard.html",
            include_str!("../templates/dashboard.html"),
        ),
    ] {
        env.add_template(name, source)
            .expect("valid bundled template");
    }
    env
});

fn page(status: u16, name: &str, ctx: minijinja::Value) -> Reply {
    match PAGES.get_template(name).and_then(|t| t.render(ctx)) {
        Ok(content) => html(status, content),
        Err(_) => html(500, "Không thể hiển thị trang"),
    }
}

pub fn get(_req: &Incoming, path: &str) -> Reply {
    match path {
        "/" => page(200, "index.html", context! {}),
        "/about" => page(200, "about.html", context! {}),
        "/dashboard" => page(200, "dashboard.html", context! {}),
        "/api/stations" => json(200, json!(report())),
        _ => page(404, "404.html", context! {}),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn station_api_and_dashboard() {
        let res = respond(
            &Request::get("/api/index/api/stations")
                .body(vec![])
                .unwrap(),
        );
        assert_eq!(res.status(), 200);
        let parsed: Report = serde_json::from_slice(res.body()).unwrap();
        assert_eq!(parsed.stations.len(), 5);
        assert_eq!(parsed.stations[0].alert_level, 2);
        let html = respond(&Request::get("/dashboard").body(vec![]).unwrap());
        assert!(String::from_utf8_lossy(html.body()).contains("/static/js/dashboard.js"));
    }
}

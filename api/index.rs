//! Local HTTP development and Vercel use exactly the same request handler.
use http::{Request, Response};
use serde_json::json;
use vercel_runtime::{Error, run, service_fn};

#[path = "../src/routes.rs"]
mod routes;

type Incoming = Request<Vec<u8>>;
type Reply = Response<Vec<u8>>;

fn reply(status: u16, content_type: &'static str, body: impl Into<Vec<u8>>) -> Reply {
    Response::builder()
        .status(status)
        .header("content-type", content_type)
        .header("x-content-type-options", "nosniff")
        .body(body.into())
        .expect("static headers")
}

fn json(status: u16, body: serde_json::Value) -> Reply {
    reply(status, "application/json; charset=utf-8", body.to_string())
}

fn html(status: u16, body: impl Into<Vec<u8>>) -> Reply {
    reply(status, "text/html; charset=utf-8", body)
}

// Accept both direct routes and requests forwarded by earlier /api/index rewrites.
fn request_path(req: &Incoming) -> &str {
    let path = req.uri().path();
    for prefix in ["/api/index", "/api/index.rs"] {
        if let Some(rest) = path.strip_prefix(prefix) {
            if rest.is_empty() {
                return "/";
            }
            if rest.starts_with('/') {
                return rest;
            }
        }
    }
    path
}

fn respond(req: &Incoming) -> Reply {
    let path = request_path(req);
    let mut response = match req.method().as_str() {
        "GET" | "HEAD" => match path {
            "/static/css/style.css" => reply(
                200,
                "text/css; charset=utf-8",
                include_bytes!("../static/css/style.css").as_slice(),
            ),
            "/static/js/dashboard.js" => reply(
                200,
                "application/javascript; charset=utf-8",
                include_bytes!("../static/js/dashboard.js").as_slice(),
            ),
            "/static/js/dashboard_bg.wasm" => reply(
                200,
                "application/wasm",
                include_bytes!("../static/js/dashboard_bg.wasm").as_slice(),
            ),
            _ => routes::get(req, path),
        },
        "OPTIONS" => reply(200, "text/plain; charset=utf-8", "OK"),
        _ => json(405, json!({"error":"Method Not Allowed"})),
    };
    if req.method() == "OPTIONS" || response.status() == 405 {
        response
            .headers_mut()
            .insert("allow", "GET, HEAD, OPTIONS".parse().unwrap());
    }
    if req.method() == "HEAD" {
        let len = response.body().len();
        response.headers_mut().insert("content-length", len.into());
        response.body_mut().clear();
    }
    response
}

async fn handler(req: vercel_runtime::Request) -> Result<Reply, Error> {
    Ok(respond(&req.map(|_| Vec::new())))
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages_assets_and_legacy_prefix() {
        for path in ["/", "/about", "/api/index/", "/api/index/about"] {
            let res = respond(&Request::get(path).body(vec![]).unwrap());
            assert_eq!(res.status(), 200, "{path}");
            assert!(String::from_utf8_lossy(res.body()).contains("0396241674"));
        }
        let bad = respond(&Request::get("/does-not-exist").body(vec![]).unwrap());
        assert_eq!(bad.status(), 404);
        assert!(String::from_utf8_lossy(bad.body()).contains("0396241674"));
        let asset = respond(
            &Request::get("/static/js/dashboard_bg.wasm")
                .body(vec![])
                .unwrap(),
        );
        assert_eq!(asset.headers()["content-type"], "application/wasm");
        assert!(asset.body().starts_with(b"\0asm"));
        let head = respond(&Request::head("/").body(vec![]).unwrap());
        assert_eq!(head.status(), 200);
        assert!(head.body().is_empty());
        assert_ne!(head.headers()["content-length"], "0");
    }
}

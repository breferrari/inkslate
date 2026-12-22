//! The MCP endpoint, driven through its router without a socket.

mod common;

use std::fs;
use std::sync::Arc;

use common::{Host, PNG};

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use http_body_util::BodyExt;
use inkslate_core::{
    Action, ActionCommand, ActionLabel, ActionName, ActionRegistry, DeviceId, DeviceRegistry,
    ProfileRegistry, Taps,
};
use inkslate_server::{McpConfig, mcp_router, pull_router};
use serde_json::{Value, json};

use tower::ServiceExt;

const STATELESS: &str = "2026-07-28";

fn host() -> Host {
    Host::with(&[("desk", "xteink-x4-pro"), ("shelf", "xteink-x3")])
}

impl Host {
    fn router(&self) -> Router {
        mcp_router(Arc::clone(&self.dock), McpConfig::default())
    }

    /// Sends one request body with extra headers. Returns the status and the
    /// parsed body, or `Null` for an empty one.
    async fn post(&self, body: &Value, headers: &[(&str, &str)]) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method(Method::POST)
            .uri("/mcp")
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let request = request.body(Body::from(body.to_string())).unwrap();
        let response = self.router().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, body)
    }

    /// Calls a tool the way a handshake-era client does and returns its result.
    async fn tool(&self, name: &str, arguments: Value) -> Value {
        let body = json!({
            "jsonrpc": "2.0", "id": 7, "method": "tools/call",
            "params": { "name": name, "arguments": arguments }
        });
        let (status, body) = self.post(&body, &[]).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body["result"].clone()
    }

    async fn tool_ok(&self, name: &str, arguments: Value) -> Value {
        let result = self.tool(name, arguments).await;
        assert_eq!(result["isError"], false, "{result}");
        let text = result["content"][0]["text"].as_str().unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(text).unwrap(),
            result["structuredContent"]
        );
        result["structuredContent"].clone()
    }

    async fn tool_error(&self, name: &str, arguments: Value) -> String {
        let result = self.tool(name, arguments).await;
        assert_eq!(result["isError"], true, "{result}");
        result["content"][0]["text"].as_str().unwrap().to_owned()
    }
}

fn stateless(method: &str, mut params: Value) -> Value {
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": STATELESS,
        "io.modelcontextprotocol/clientInfo": { "name": "test", "version": "1" },
        "io.modelcontextprotocol/clientCapabilities": {}
    });
    json!({ "jsonrpc": "2.0", "id": "a", "method": method, "params": params })
}

fn focus() -> Value {
    json!({ "layout": "focus", "payload": { "session": "Deep work", "target": "Ship MCP" } })
}

#[tokio::test]
async fn handshake_era() {
    let host = host();
    let init = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                    "clientInfo": { "name": "test", "version": "1" } }
    });
    let (status, body) = host.post(&init, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["id"], 1);
    assert_eq!(body["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(body["result"]["serverInfo"]["name"], "inkslate");
    assert!(body["result"]["capabilities"]["tools"].is_object());
    assert!(body["result"].get("resultType").is_none());

    let mut newer = init.clone();
    newer["params"]["protocolVersion"] = "2099-01-01".into();
    let (_, body) = host.post(&newer, &[]).await;
    assert_eq!(body["result"]["protocolVersion"], "2025-11-25");

    let note = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
    let (status, body) = host.post(&note, &[]).await;
    assert_eq!((status, body), (StatusCode::ACCEPTED, Value::Null));

    let ping = json!({ "jsonrpc": "2.0", "id": "p", "method": "ping" });
    let (_, body) = host
        .post(&ping, &[("mcp-protocol-version", "2025-06-18")])
        .await;
    assert_eq!(body, json!({ "jsonrpc": "2.0", "id": "p", "result": {} }));

    let (status, _) = host
        .post(&ping, &[("mcp-protocol-version", "1999-01-01")])
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn stateless_era() {
    let host = host();
    let version = ("mcp-protocol-version", STATELESS);

    let discover = stateless("server/discover", json!({}));
    let (status, body) = host
        .post(&discover, &[version, ("mcp-method", "server/discover")])
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let result = &body["result"];
    assert_eq!(result["resultType"], "complete");
    assert_eq!(result["supportedVersions"], json!([STATELESS]));
    assert!(result["capabilities"]["tools"].is_object());
    assert!(result["ttlMs"].is_u64() && result["cacheScope"].is_string());
    assert_eq!(
        result["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
        "inkslate"
    );

    let list = stateless("tools/list", json!({}));
    let (_, body) = host
        .post(&list, &[version, ("mcp-method", "tools/list")])
        .await;
    assert_eq!(body["result"]["resultType"], "complete");
    assert_eq!(body["result"]["tools"].as_array().unwrap().len(), 10);
    assert!(body["result"]["ttlMs"].is_u64());

    let call = stateless(
        "tools/call",
        json!({ "name": "dock_list_devices", "arguments": {} }),
    );
    let headers = [
        version,
        ("mcp-method", "tools/call"),
        ("mcp-name", "dock_list_devices"),
    ];
    let (status, body) = host.post(&call, &headers).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["result"]["resultType"], "complete");
    assert_eq!(body["result"]["isError"], false);
}

#[tokio::test]
async fn stateless_rejections() {
    let host = host();
    let version = ("mcp-protocol-version", STATELESS);
    let list = stateless("tools/list", json!({}));
    let call = stateless(
        "tools/call",
        json!({ "name": "dock_status", "arguments": {} }),
    );
    let code = |body: &Value| body["error"]["code"].as_i64().unwrap();

    let (status, body) = host.post(&list, &[("mcp-method", "tools/list")]).await;
    assert_eq!(
        (status, code(&body)),
        (StatusCode::BAD_REQUEST, -32020),
        "no version header"
    );

    let (status, body) = host
        .post(&list, &[version, ("mcp-method", "tools/call")])
        .await;
    assert_eq!(
        (status, code(&body)),
        (StatusCode::BAD_REQUEST, -32020),
        "method header"
    );

    let headers = [
        version,
        ("mcp-method", "tools/call"),
        ("mcp-name", "dock_set_layout"),
    ];
    let (status, body) = host.post(&call, &headers).await;
    assert_eq!(
        (status, code(&body)),
        (StatusCode::BAD_REQUEST, -32020),
        "name header"
    );

    let mut old = list.clone();
    old["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"] = "1900-01-01".into();
    let (status, body) = host
        .post(&old, &[version, ("mcp-method", "tools/list")])
        .await;
    assert_eq!((status, code(&body)), (StatusCode::BAD_REQUEST, -32022));
    assert_eq!(body["error"]["data"]["requested"], "1900-01-01");
    assert!(
        body["error"]["data"]["supported"]
            .as_array()
            .unwrap()
            .contains(&json!(STATELESS))
    );

    let mut bare = list.clone();
    bare["params"]["_meta"]
        .as_object_mut()
        .unwrap()
        .remove("io.modelcontextprotocol/clientCapabilities");
    let (status, body) = host
        .post(&bare, &[version, ("mcp-method", "tools/list")])
        .await;
    assert_eq!((status, code(&body)), (StatusCode::BAD_REQUEST, -32602));

    let unknown = stateless("resources/list", json!({}));
    let (status, body) = host
        .post(&unknown, &[version, ("mcp-method", "resources/list")])
        .await;
    assert_eq!((status, code(&body)), (StatusCode::NOT_FOUND, -32601));
}

#[tokio::test]
async fn transport_rules() {
    let host = host();
    let send =
        |method: Method, uri: &'static str, content_type: &'static str, body: &'static str| {
            let router = host.router();
            async move {
                let request = Request::builder()
                    .method(method)
                    .uri(uri)
                    .header("content-type", content_type)
                    .body(Body::from(body))
                    .unwrap();
                router.oneshot(request).await.unwrap().status()
            }
        };
    let ping = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;

    assert_eq!(
        send(Method::POST, "/mcp", "application/json", ping).await,
        StatusCode::OK
    );
    assert_eq!(
        send(Method::GET, "/mcp", "application/json", "").await,
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(
        send(Method::DELETE, "/mcp", "application/json", "").await,
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(
        send(Method::POST, "/mcp", "text/plain", ping).await,
        StatusCode::UNSUPPORTED_MEDIA_TYPE
    );
    assert_eq!(
        send(Method::POST, "/mcp", "application/json", "{not json").await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        send(Method::POST, "/mcp", "application/json", "[]").await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        send(Method::POST, "/", "application/json", ping).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        send(Method::GET, "/d/desk/frame.bmp", "application/json", "").await,
        StatusCode::NOT_FOUND
    );

    let unknown = json!({ "jsonrpc": "2.0", "id": 1, "method": "resources/list" });
    let (status, body) = host.post(&unknown, &[]).await;
    assert_eq!(
        (status, body["error"]["code"].as_i64()),
        (StatusCode::OK, Some(-32601))
    );
}

#[tokio::test]
async fn foreign_origins_are_refused() {
    let host = host();
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });

    let (status, _) = host
        .post(&ping, &[("origin", "https://evil.example")])
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = host
        .post(&ping, &[("origin", "http://localhost:8787")])
        .await;
    assert_eq!(status, StatusCode::OK);

    let call = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": "dock_set_layout", "arguments": focus() }
    });
    let (status, _) = host
        .post(&call, &[("origin", "https://evil.example")])
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(
        host.dock.status(None).unwrap().frame.is_none(),
        "nothing was rendered"
    );
}

#[tokio::test]
async fn rate_limit() {
    let host = host();
    let config = McpConfig {
        requests_per_minute: 2,
        ..McpConfig::default()
    };
    let router = mcp_router(Arc::clone(&host.dock), config);
    let mut statuses = Vec::new();
    for _ in 0..3 {
        let request = Request::builder()
            .method(Method::POST)
            .uri("/mcp")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#))
            .unwrap();
        statuses.push(router.clone().oneshot(request).await.unwrap().status());
    }
    assert_eq!(
        statuses,
        [
            StatusCode::OK,
            StatusCode::OK,
            StatusCode::TOO_MANY_REQUESTS
        ]
    );
}

#[tokio::test]
async fn tool_list_is_fixed() {
    let host = host();
    let list = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    let (_, body) = host.post(&list, &[]).await;
    let tools = body["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "dock_set_layout",
            "dock_set_image",
            "dock_playlist",
            "dock_deck",
            "dock_macropad",
            "dock_status",
            "dock_list_devices",
            "dock_ask",
            "dock_answer",
            "dock_withdraw"
        ]
    );
    for tool in tools {
        assert_eq!(tool["inputSchema"]["type"], "object", "{}", tool["name"]);
        assert!(
            tool["description"]
                .as_str()
                .is_some_and(|text| !text.is_empty())
        );
    }
}

#[tokio::test]
async fn set_layout_and_status() {
    let host = host();
    let frame = host.tool_ok("dock_set_layout", focus()).await;
    assert_eq!(frame["layout"], "focus");
    assert_eq!(frame["device_id"], "desk");
    assert_eq!(
        (frame["width"].as_u64(), frame["height"].as_u64()),
        (Some(480), Some(800))
    );

    let mut shelf = focus();
    shelf["device_id"] = "shelf".into();
    shelf["mode"] = "gray4".into();
    shelf["orientation"] = "portrait".into();
    let frame = host.tool_ok("dock_set_layout", shelf).await;
    assert_eq!(
        (frame["width"].as_u64(), frame["height"].as_u64()),
        (Some(528), Some(792))
    );

    let status = host.tool_ok("dock_status", json!({})).await;
    assert_eq!(status["device_id"], "desk");
    assert_eq!(status["frame"]["layout"], "focus");
    assert!(status["last_pull"].is_null());
    let status = host
        .tool_ok("dock_status", json!({ "device_id": "shelf" }))
        .await;
    assert_eq!(status["profile_id"], "xteink-x3");
}

#[tokio::test]
async fn mode_and_dither() {
    let host = host();
    let mut mono = focus();
    mono["mode"] = "mono1".into();
    let frame = host.tool_ok("dock_set_layout", mono).await;
    assert_eq!(frame["mode"], "mono1");
    let stored = fs::read(host.data.frame_file(&DeviceId::new("desk").unwrap())).unwrap();
    assert_eq!(stored.len(), 62 + 60 * 800);

    let ordered = host
        .tool_ok("dock_set_image", json!({ "file_path": "art.png" }))
        .await;
    let diffused = host
        .tool_ok(
            "dock_set_image",
            json!({ "file_path": "art.png", "dither": "floyd_steinberg" }),
        )
        .await;
    assert_eq!(diffused["mode"], "gray4");
    assert_ne!(ordered["hash"], diffused["hash"]);
}

#[tokio::test]
async fn tool_errors_are_results() {
    let host = host();
    let mut mode = focus();
    mode["mode"] = "gray16".into();
    let mut dither = focus();
    dither["dither"] = "noise".into();
    let mut turned = focus();
    turned["orientation"] = "landscape-cw".into();
    let cases = [
        (
            "dock_set_layout",
            json!({ "layout": "focus", "payload": {} }),
        ),
        (
            "dock_set_layout",
            json!({ "layout": "nope", "payload": {} }),
        ),
        (
            "dock_set_layout",
            json!({ "device_id": "nope", "layout": "focus", "payload": { "session": "s", "target": "t" } }),
        ),
        (
            "dock_set_layout",
            json!({ "deviceId": "shelf", "layout": "focus", "payload": { "session": "s", "target": "t" } }),
        ),
        ("dock_set_layout", mode),
        ("dock_set_layout", dither),
        ("dock_set_layout", turned),
        ("dock_set_image", json!({})),
        ("dock_set_image", json!({ "file_path": "../devices.json" })),
        (
            "dock_set_image",
            json!({ "file_path": "art.png", "url": "https://example.com/a.png" }),
        ),
        (
            "dock_set_image",
            json!({ "image_base64": "aGk=", "media_type": "image/png" }),
        ),
        ("dock_playlist", json!({ "action": "set" })),
        ("dock_playlist", json!({ "action": "advance" })),
        ("dock_playlist", json!({ "action": "delete" })),
        ("dock_status", json!({ "device_id": "NOT A SLUG" })),
        ("dock_list_devices", json!({ "extra": true })),
    ];
    for (name, arguments) in cases {
        let shown = arguments.to_string();
        let message = host.tool_error(name, arguments).await;
        assert!(!message.is_empty(), "{name} {shown}");
    }
    assert!(host.dock.status(None).unwrap().frame.is_none());

    let unknown = json!({
        "jsonrpc": "2.0", "id": 3, "method": "tools/call",
        "params": { "name": "device_rotate_token", "arguments": {} }
    });
    let (_, body) = host.post(&unknown, &[]).await;
    assert_eq!(body["error"]["code"], -32602);
    assert_eq!(
        body["error"]["message"],
        "Unknown tool: device_rotate_token"
    );
}

#[tokio::test]
async fn set_image_both_ways() {
    let host = host();
    let by_path = host
        .tool_ok(
            "dock_set_image",
            json!({ "file_path": "art.png", "presentation": "captioned", "title": "Art" }),
        )
        .await;
    assert_eq!(by_path["layout"], "image");
    assert_eq!(by_path["show_stamp"], false);

    let encoded = STANDARD.encode(PNG);
    let inline = host
        .tool_ok(
            "dock_set_image",
            json!({ "image_base64": encoded, "media_type": "image/png", "fit": "contain", "show_stamp": true }),
        )
        .await;
    assert_eq!(inline["show_stamp"], true);
    assert_ne!(inline["hash"], by_path["hash"]);
}

#[tokio::test]
async fn playlist_actions() {
    let host = host();
    let empty = host
        .tool_ok("dock_playlist", json!({ "action": "get" }))
        .await;
    assert_eq!(empty["entries"], json!([]));

    let set = host
        .tool_ok(
            "dock_playlist",
            json!({
                "action": "set", "interval_seconds": 600,
                "entries": [focus(), { "layout": "image", "file_path": "art.png" }]
            }),
        )
        .await;
    assert_eq!(set["entries"], json!(["focus", "image"]));
    assert_eq!(set["index"], 0);
    assert_eq!(set["frame"]["layout"], "focus");

    let advanced = host
        .tool_ok("dock_playlist", json!({ "action": "advance" }))
        .await;
    assert_eq!(advanced["index"], 1);
    assert_eq!(advanced["frame"]["layout"], "image");
    let got = host
        .tool_ok("dock_playlist", json!({ "action": "get" }))
        .await;
    assert_eq!(got["index"], 1);
    assert_eq!(
        host.tool_ok("dock_status", json!({})).await["playlist"]["index"],
        1
    );
}

#[tokio::test]
async fn deck_set_read_and_cleared() {
    let host = host();
    let none = json!({ "device_id": "desk", "pages": [] });
    assert_eq!(host.tool_ok("dock_deck", json!({})).await, none);
    let mut named = focus();
    named["name"] = "Today".into();
    let set = host
        .tool_ok("dock_deck", json!({ "pages": [named, focus()] }))
        .await;
    assert_eq!(set["pages"][0]["name"], "TODAY");
    assert_eq!(set["pages"][1]["payload"]["target"], "Ship MCP");
    assert!(set["set_at"].is_string());
    assert_eq!(host.tool_ok("dock_deck", json!({})).await, set);
    let status = host.tool_ok("dock_status", json!({})).await;
    assert_eq!(status["deck_pages"], 2);
    assert!(status["frame"].is_null(), "the sleep frame is not set");
    let shelf = json!({ "device_id": "shelf" });
    assert_eq!(host.tool_ok("dock_deck", shelf).await["pages"], json!([]));

    for pages in [
        json!([focus(), { "layout": "image", "file_path": "art.png" }]),
        json!([focus(), { "layout": "focus", "payload": {} }]),
        json!(vec![focus(); 9]),
        json!([{ "name": "A long name", "layout": "focus", "payload": focus()["payload"] }]),
    ] {
        host.tool_error("dock_deck", json!({ "pages": pages }))
            .await;
    }
    host.tool_error("dock_deck", json!({ "page": [] })).await;
    assert_eq!(host.tool_ok("dock_deck", json!({})).await, set);

    let cleared = host.tool_ok("dock_deck", json!({ "pages": [] })).await;
    assert_eq!(cleared, none);
    let status = host.tool_ok("dock_status", json!({})).await;
    assert!(status.get("deck_pages").is_none());
}

#[tokio::test]
async fn tokens_never_leave() {
    let host = host();
    host.tool_ok("dock_set_layout", focus()).await;
    let mut seen = String::new();
    for (name, arguments) in [
        ("dock_list_devices", json!({})),
        ("dock_status", json!({})),
        ("dock_status", json!({ "device_id": "shelf" })),
        ("dock_playlist", json!({ "action": "get" })),
        ("dock_set_image", json!({ "file_path": "../devices.json" })),
        (
            "dock_set_image",
            json!({ "file_path": host.data.devices_file().to_str().unwrap() }),
        ),
    ] {
        seen.push_str(&host.tool(name, arguments).await.to_string());
    }
    let devices = host.tool_ok("dock_list_devices", json!({})).await;
    assert_eq!(devices["devices"].as_array().unwrap().len(), 2);
    assert_eq!(devices["devices"][0]["is_primary"], true);
    for token in &host.tokens {
        assert!(!seen.contains(token.as_str()));
    }
    assert!(!seen.contains("pull_token"));
}

#[tokio::test]
async fn listeners_do_not_share_routes() {
    let host = host();
    let pull = pull_router(
        Arc::clone(&host.dock),
        inkslate_server::PullConfig::default(),
    );
    let request = Request::builder()
        .method(Method::POST)
        .uri("/mcp")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", host.tokens[0]))
        .body(Body::from(
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
        ))
        .unwrap();
    let status = pull.oneshot(request).await.unwrap().status();
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "the public listener has no MCP route"
    );
}

impl Host {
    fn enable_actions(&self, name: &str) -> String {
        let profiles = ProfileRegistry::builtin().unwrap();
        let mut devices = DeviceRegistry::load(&self.data.devices_file(), &profiles).unwrap();
        let id = DeviceId::new(name).unwrap();
        let secret = devices.enable_actions(&id).unwrap().expose().to_owned();
        devices.save(&self.data.devices_file()).unwrap();
        secret
    }
}

#[tokio::test]
async fn approval_asked_and_read() {
    let host = host();
    let secret = host.enable_actions("desk");
    let none = host.tool_error("dock_answer", json!({ "id": "x" })).await;
    assert!(none.contains("no approval has been asked"), "{none}");

    let asked = host
        .tool_ok(
            "dock_ask",
            json!({
                "asker": "deploy-bot",
                "question": "Ship build 412?",
                "facts": [{ "name": "Branch", "value": "main" }],
                "changes": ["+ retries: 5"],
                "limit_seconds": 120
            }),
        )
        .await;
    assert_eq!(asked["state"], "pending");
    assert_eq!(asked["device_id"], "desk");
    assert_eq!(asked["question"], "Ship build 412?");
    assert_eq!(asked["id"].as_str().unwrap().len(), 16);
    assert!(asked["expires_at"].is_string());

    let id = json!({ "id": asked["id"] });
    let read = host.tool_ok("dock_answer", id.clone()).await;
    assert_eq!(read, asked);
    let second = host
        .tool_error("dock_ask", json!({ "asker": "a", "question": "b" }))
        .await;
    assert!(
        second.contains("already has a pending approval"),
        "{second}"
    );

    let withdrawn = host.tool_ok("dock_withdraw", id.clone()).await;
    assert_eq!(withdrawn["state"], "withdrawn");
    assert!(withdrawn.get("expires_at").is_none());
    assert_eq!(host.tool_ok("dock_answer", id).await, withdrawn);
    for shown in [asked.to_string(), withdrawn.to_string()] {
        assert!(!shown.contains(&secret));
        assert!(!shown.contains(&host.tokens[0]));
    }
}

#[tokio::test]
async fn approval_tools_refuse() {
    let host = host();
    let off = host
        .tool_error("dock_ask", json!({ "asker": "a", "question": "b" }))
        .await;
    assert!(off.contains("actions are off for desk"), "{off}");

    host.enable_actions("shelf");
    for (arguments, expected) in [
        (json!({ "device_id": "shelf", "question": "b" }), "asker"),
        (
            json!({ "device_id": "shelf", "asker": "a", "question": "b", "extra": 1 }),
            "extra",
        ),
        (
            json!({ "device_id": "shelf", "asker": "a", "question": "b", "limit_seconds": 0 }),
            "time limit",
        ),
        (
            json!({ "device_id": "shelf", "asker": "a", "question": "x".repeat(81) }),
            "over 80 characters",
        ),
    ] {
        let message = host.tool_error("dock_ask", arguments).await;
        assert!(message.contains(expected), "{message}");
    }
    let none = host
        .tool_error("dock_withdraw", json!({ "device_id": "shelf", "id": "x" }))
        .await;
    assert!(none.contains("no pending approval"), "{none}");
}

#[tokio::test]
async fn answers_belong_to_their_asker() {
    let host = host();
    host.enable_actions("desk");
    let ask = |asker: &str| json!({ "asker": asker, "question": "Go?" });
    let first = host.tool_ok("dock_ask", ask("a")).await;
    let first = json!({ "id": first["id"] });
    host.tool_ok("dock_withdraw", first.clone()).await;
    let second = host.tool_ok("dock_ask", ask("b")).await;

    for tool in ["dock_answer", "dock_withdraw"] {
        let message = host.tool_error(tool, json!({})).await;
        assert!(message.contains("missing field `id`"), "{message}");
        let message = host.tool_error(tool, first.clone()).await;
        assert!(message.contains("no longer"), "{message}");
    }
    let read = host
        .tool_ok("dock_answer", json!({ "id": second["id"] }))
        .await;
    assert_eq!(read, second);

    let status = host.tool_ok("dock_status", json!({})).await;
    assert_eq!(status["approval_pending"], true);
    assert!(status.get("approval").is_none(), "{status}");
}

/// Text that is only in the commands of [`Host::add_actions`].
const COMMAND_TEXT: [&str; 2] = ["inkslate-secret-program", "hunter2"];

impl Host {
    /// Adds `lamp`, with a command, and `note`, without one. Returns the bytes
    /// of the file that holds them.
    fn add_actions(&self) -> Vec<u8> {
        let mut registry = ActionRegistry::default();
        let command = ActionCommand::new(COMMAND_TEXT.map(str::to_owned).into()).unwrap();
        for (name, command) in [("lamp", Some(command)), ("note", None)] {
            let action = Action {
                name: ActionName::new(name).unwrap(),
                label: ActionLabel::new("Desk Lamp").unwrap(),
                taps: Taps::One,
                command,
            };
            registry.add(action).unwrap();
        }
        registry.save(&self.data.actions_file()).unwrap();
        fs::read(self.data.actions_file()).unwrap()
    }
}

#[tokio::test]
async fn macropad_set_read_and_cleared() {
    let host = host();
    host.enable_actions("desk");
    host.add_actions();
    let set = json!({ "keys": ["note", "lamp"], "states": { "lamp": "on" } });
    let set = host.tool_ok("dock_macropad", set).await;
    let lamp = json!({
        "name": "lamp", "label": "Desk Lamp", "taps": 1, "state": "ON",
        "last_press": null, "has_command": true
    });
    assert_eq!(set["device_id"], "desk");
    assert_eq!(set["keys"], json!(["note", "lamp"]));
    assert_eq!(set["actions"][0], lamp);
    assert_eq!(set["actions"][1]["has_command"], false);
    assert_eq!(host.tool_ok("dock_macropad", json!({})).await, set);

    for bad in [
        json!({ "keys": ["note", "nope"] }),
        json!({ "keys": ["note", "note"] }),
        json!({ "keys": ["note"], "states": { "nope": "ON" } }),
        json!({ "keys": ["note"], "states": { "lamp": "RUNNING" } }),
        json!({ "keys": ["note"], "states": { "lamp": "two words" } }),
        json!({ "keys": ["note"], "device_id": "shelf" }),
        json!({ "key": ["note"] }),
    ] {
        host.tool_error("dock_macropad", bad).await;
    }
    assert_eq!(host.tool_ok("dock_macropad", json!({})).await, set);

    let quiet = json!({ "states": { "lamp": "" } });
    let quiet = host.tool_ok("dock_macropad", quiet).await;
    assert_eq!(quiet["keys"], set["keys"]);
    assert!(quiet["actions"][0]["state"].is_null());
    let cleared = host.tool_ok("dock_macropad", json!({ "keys": [] })).await;
    assert_eq!(cleared["keys"], json!([]));
    assert_eq!(cleared["actions"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn no_tool_reaches_a_command() {
    let host = host();
    host.enable_actions("desk");
    let file = host.add_actions();
    let list = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    let (_, listed) = host.post(&list, &[]).await;
    let mut seen = listed.to_string();
    let actions = host.data.actions_file();
    let actions = actions.to_str().unwrap();

    let calls = [
        ("dock_set_layout", focus()),
        ("dock_set_image", json!({ "file_path": "art.png" })),
        (
            "dock_playlist",
            json!({ "action": "set", "interval_seconds": 60, "entries": [focus()] }),
        ),
        ("dock_deck", json!({ "pages": [focus()] })),
        (
            "dock_macropad",
            json!({ "keys": ["lamp"], "states": { "lamp": "ON" } }),
        ),
        ("dock_status", json!({})),
        ("dock_list_devices", json!({})),
        ("dock_ask", json!({ "asker": "bot", "question": "Ship?" })),
        ("dock_answer", json!({ "id": "x" })),
        ("dock_withdraw", json!({ "id": "x" })),
    ];
    let names: Vec<&str> = calls.iter().map(|(name, _)| *name).collect();
    let tools = listed["result"]["tools"].as_array().unwrap();
    assert!(tools.iter().all(|tool| {
        let name = tool["name"].as_str().unwrap();
        names.contains(&name)
    }));
    assert_eq!(names.len(), tools.len());

    for (tool, arguments) in calls {
        seen.push_str(&host.tool(tool, arguments.clone()).await.to_string());
        for field in ["command", "program", "actions", "label", "taps", "env"] {
            let mut more = arguments.clone();
            more[field] = json!(["sh", "-c", "true"]);
            let refused = host.tool_error(tool, more).await;
            assert!(
                refused.starts_with("invalid arguments"),
                "{tool} {field}: {refused}"
            );
        }
    }
    for tool in ["dock_set_image", "dock_playlist"] {
        for path in [actions, "../actions.json"] {
            let image = json!({ "layout": "image", "file_path": path });
            let arguments = match tool {
                "dock_set_image" => json!({ "file_path": path }),
                _ => json!({ "action": "set", "interval_seconds": 60, "entries": [image] }),
            };
            seen.push_str(&host.tool_error(tool, arguments).await);
        }
    }
    fs::write(actions, [&file[..], b"hunter2"].concat()).unwrap();
    seen.push_str(&host.tool_error("dock_macropad", json!({})).await);

    fs::write(actions, &file).unwrap();
    seen.push_str(&host.tool_ok("dock_macropad", json!({})).await.to_string());
    for text in COMMAND_TEXT {
        assert!(!seen.contains(text), "{text}");
    }
    assert_eq!(fs::read(actions).unwrap(), file);
}

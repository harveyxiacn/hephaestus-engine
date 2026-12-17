use futures_util::{SinkExt, StreamExt};
use heph_daemon::Server;
use reqwest::{Client, StatusCode};
use serde_json::{Value, json};
use std::{fs, time::Duration};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Message, client::IntoClientRequest},
};

#[tokio::test]
async fn loopback() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    let p = heph_verify::LoadedProject::load("../../examples/xr-spatial-lab")?;
    for (name, data) in p.files {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, data)?;
    }
    let studio = root.join("dist/studio");
    fs::create_dir_all(&studio)?;
    fs::write(studio.join("index.html"), "studio")?;
    let srv = Server::bind(root, 0, Some(studio), true).await?;
    let c = srv.credentials();
    let token = c["token"].as_str().unwrap();
    let base = format!("http://127.0.0.1:{}", c["port"]);
    let task = tokio::spawn(srv.run());
    let client = Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(10))
        .build()?;
    let get = |path: &str| client.get(format!("{base}/v1/{path}")).bearer_auth(token);
    let post = |path: &str, a: Value| {
        client
            .post(format!("{base}/v1/{path}"))
            .bearer_auth(token)
            .json(&a)
    };
    assert_eq!(client.get(&base).send().await?.text().await?, "studio");
    assert_eq!(
        client
            .get(format!("{base}/v1/status"))
            .send()
            .await?
            .status(),
        401
    );
    let resp = get("scene/snapshot").send().await?.error_for_status()?;
    assert_eq!(resp.headers()["heph-tick"], "0");
    assert_eq!(resp.headers()["heph-digest"].len(), 16);
    let etag = resp.headers()["etag"].clone();
    let scene: Value = resp.json().await?;
    assert!(scene["doc"]["entities"].is_array());
    assert_eq!(
        get("scene/snapshot")
            .header("if-none-match", etag)
            .send()
            .await?
            .status(),
        304
    );
    let unknown = post("step", json!({"typo":1})).send().await?;
    assert_eq!(unknown.status(), 422);
    assert_eq!(unknown.json::<Value>().await?["error"]["pointer"], "/typo");
    let preview = post(
        "scene/patch",
        json!({"ops":[{"op":"replace","path":"/name","value":"Preview"}],"dryRun":true}),
    )
    .send()
    .await?
    .json::<Value>()
    .await?;
    assert_eq!(preview["scene"]["name"], "Preview");
    assert_eq!(
        get("scene").send().await?.json::<Value>().await?["doc"],
        scene["doc"]
    );
    let bridge = json!({
        "tick":"0","session":{"mode":"vr","synthetic":true,"grantedCaps":["6dof"]},
        "head":{"pos":[0,1.5,0],"rot":[0,0,0,1]},"hands":[]
    });
    post("xr/pose", json!({"mode":"inject","frame":bridge}))
        .send()
        .await?
        .error_for_status()?;
    post("step", json!({"ticks":1}))
        .send()
        .await?
        .error_for_status()?;
    assert_eq!(
        get("xr/pose").send().await?.json::<Value>().await?["items"][0]["head"]["p"][1],
        98304
    );
    for path in [
        "scene/list",
        "entities?detail=full",
        "events",
        "digests",
        "world/contacts",
        "time",
    ] {
        get(path).send().await?.error_for_status()?;
    }
    let hits = post("raycast", json!({"rays":[{"from":[0,3,0],"dir":[0,-1,0]}]}))
        .send()
        .await?
        .json::<Value>()
        .await?;
    assert_eq!(hits["hits"].as_array().unwrap().len(), 1);
    let mut ids = vec![];
    for _ in 0..2 {
        let data: Value = post("play/start", json!({}))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        ids.push(data["playId"].as_str().unwrap().to_owned());
    }
    assert_ne!(ids[0], ids[1]);
    let ticket: Value = post("bridge/ticket", json!({"topics":["scene","runtime"]}))
        .header("heph-play", &ids[0])
        .send()
        .await?
        .json()
        .await?;
    let request = || {
        let mut r = ticket["wsUrl"]
            .as_str()
            .unwrap()
            .into_client_request()
            .unwrap();
        r.headers_mut()
            .insert("sec-websocket-protocol", "heph.bridge.v1".parse().unwrap());
        r
    };
    let (mut ws, _) = connect_async(request()).await?;
    assert!(connect_async(request()).await.is_err());
    ws.send(Message::text(
        json!({"v":1,"type":"hello","payload":{}}).to_string(),
    ))
    .await?;
    macro_rules! next {
        () => {{
            let msg = tokio::time::timeout(Duration::from_secs(4), ws.next())
                .await?
                .unwrap()?;
            serde_json::from_str::<Value>(msg.to_text()?)?
        }};
    }
    for kind in ["hello.ok", "scene.snapshot", "runtime.keyframe"] {
        assert_eq!(next!()["type"], kind)
    }
    let snapshot: Value = post("snapshot", json!({}))
        .header("heph-play", &ids[0])
        .send()
        .await?
        .json()
        .await?;
    let frame = heph_schema::XRInputFrame {
        tracking: 1,
        head: Some(Default::default()),
        ..Default::default()
    };
    post("xr/pose", json!({"mode":"inject","frame":frame}))
        .header("heph-play", &ids[0])
        .send()
        .await?
        .error_for_status()?;
    let step = |id: &str| post("step", json!({"ticks":3})).header("heph-play", id);
    let a: Value = step(&ids[0])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    assert_eq!(a["tick"], 3);
    assert!(a["poses"].is_array());
    assert_eq!(next!()["payload"]["tick"], 3);
    let status: Value = get("status")
        .header("heph-play", &ids[1])
        .send()
        .await?
        .json()
        .await?;
    assert_eq!(status["tick"], 0);
    let b: Value = step(&ids[1]).send().await?.json().await?;
    assert_ne!(a["digest"], b["digest"]);
    let restored: Value = post("restore", json!({"snapshotId":snapshot["snapshotId"]}))
        .header("heph-play", &ids[0])
        .send()
        .await?
        .json()
        .await?;
    assert_eq!(restored["digest"], snapshot["digest"]);
    for (kind, reply) in [("ping", "pong"), ("resync", "scene.snapshot")] {
        ws.send(Message::text(
            json!({"v":1,"type":kind,"payload":{"topic":"scene"}}).to_string(),
        ))
        .await?;
        let mut msg = next!();
        if msg["type"] == "runtime.keyframe" {
            msg = next!()
        }
        assert_eq!(msg["type"], reply)
    }
    assert_eq!(
        post("export/threejs", json!({"outDir":"../escape"}))
            .send()
            .await?
            .status(),
        StatusCode::FORBIDDEN
    );
    let output: Value = post("export/threejs", json!({"outDir":"dist/web"}))
        .send()
        .await?
        .json()
        .await?;
    assert_eq!(output["status"], "succeeded", "{output}");
    for f in ["index.html", "scene.json", "manifest.json"] {
        assert!(root.join("dist/web").join(f).is_file())
    }
    task.abort();
    Ok(())
}

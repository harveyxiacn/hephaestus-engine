use base64::{Engine as _, engine::general_purpose::STANDARD};
use heph_daemon::Server;
use serde_json::{Value, json};
use std::fs;

#[tokio::test]
async fn hosted_and_authenticated_forge() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    for (name, data) in heph_verify::LoadedProject::load("../../examples/xr-spatial-lab")?.files {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, data)?;
    }
    let studio = root.join("dist");
    fs::create_dir_all(&studio)?;
    fs::write(studio.join("index.html"), "studio")?;
    let client = reqwest::Client::builder().no_proxy().build()?;
    for hosted in [false, true] {
        let server = Server::bind(root, 0, hosted.then(|| studio.clone()), false).await?;
        let c = server.credentials();
        let base = format!("http://127.0.0.1:{}", c["port"]);
        let token = c["token"].as_str().unwrap();
        let task = tokio::spawn(server.run());
        let url = format!("{base}/v1/forge");
        let get = || client.get(format!("{url}/presets"));
        let build = || client.post(format!("{url}/build"));
        let presets: Value = get()
            .bearer_auth(token)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        assert_eq!(
            presets.as_array().unwrap().len(),
            heph_forge::assets::BUILTIN_RECIPE_NAMES.len()
        );
        for p in presets.as_array().unwrap() {
            assert_eq!(p["name"], p["recipe"]["name"]);
            heph_forge::ForgeRecipe::from_json(&p["recipe"].to_string())?;
        }
        assert_eq!(
            get()
                .header("sec-fetch-site", "same-origin")
                .send()
                .await?
                .status(),
            if hosted { 200 } else { 401 }
        );
        assert_eq!(
            get()
                .header("origin", &base)
                .bearer_auth("wrong")
                .send()
                .await?
                .status(),
            401
        );
        assert_eq!(
            client
                .get(format!("{base}/v1/status"))
                .header("origin", &base)
                .send()
                .await?
                .status(),
            401
        );
        for origin in ["http://localhost:123", "https://example.com"] {
            assert_eq!(
                build()
                    .header("origin", origin)
                    .json(&json!({}))
                    .send()
                    .await?
                    .status(),
                401
            );
        }
        if hosted {
            for bad in [
                json!({}),
                json!({"preset":"unknown"}),
                json!({"preset":"gate_arch","lod":3}),
                json!({"preset":"gate_arch","recipe":presets[0]["recipe"]}),
            ] {
                assert_eq!(
                    build()
                        .header("origin", &base)
                        .json(&bad)
                        .send()
                        .await?
                        .status(),
                    422
                );
            }
            let result: Value = build()
                .header("origin", &base)
                .json(&json!({"recipe":presets[0]["recipe"],"lod":2}))
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            let bytes = STANDARD.decode(result["glbBase64"].as_str().unwrap())?;
            assert_eq!(result["lod"], 2);
            assert_eq!(result["glbHash"], heph_forge::blake3_hex(&bytes));
            assert_eq!(result["contentHash"].as_str().unwrap().len(), 64);
            assert!(result["buildMs"].as_f64().unwrap() > 0.0);
            assert_eq!(
                result["stats"]["lodTriangles"][2],
                heph_forge::validate_glb(&bytes)?.triangles
            );
            let binary = client
                .post(format!("{url}/glb"))
                .bearer_auth(token)
                .json(&json!({"preset":presets[0]["name"],"lod":2}))
                .send()
                .await?
                .error_for_status()?;
            assert_eq!(binary.headers()["content-type"], "model/gltf-binary");
            assert!(
                binary.headers()["content-disposition"]
                    .to_str()?
                    .contains("gate_arch-lod2.glb")
            );
            assert_eq!(binary.bytes().await?, bytes);
        }
        task.abort();
        let _ = task.await;
    }
    Ok(())
}

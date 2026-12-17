use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand, ValueEnum};
use heph_daemon::{Engine, Server};
use heph_verify::{self as verify, LoadedProject};

use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Parser)]
#[command(version, about = "Hephaestus headless project tools")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Scaffold an embedded example into an empty directory.
    New {
        dir: PathBuf,
        #[arg(long, value_enum, default_value = "kart")]
        template: Template,
    },
    /// Run contract checks. Optionally write a signed evidence bundle.
    Check {
        #[arg(default_value = ".")]
        project_dir: PathBuf,
        #[arg(long)]
        json: bool,
        #[arg(long)]
        evidence: Option<PathBuf>,
    },
    /// Execute all specs, or a single project-relative spec.
    Test {
        #[arg(default_value = ".")]
        project_dir: PathBuf,
        #[arg(long)]
        spec: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Replay deterministic fixed ticks with neutral inputs.
    Replay {
        project_dir: PathBuf,
        #[arg(long, default_value_t = 120)]
        ticks: u64,
        #[arg(long)]
        verify: bool,
    },
    /// Serve the authenticated loopback API and optionally Studio.
    Serve {
        #[arg(default_value = ".")]
        project_dir: PathBuf,
        #[arg(long, default_value_t = 0)]
        port: u16,
        #[arg(long,num_args=0..=1,default_missing_value="apps/web-studio/dist")]
        studio: Option<PathBuf>,
    },
    /// Build an offline Three.js scene viewer.
    Export {
        #[arg(default_value = ".")]
        project_dir: PathBuf,
        #[arg(long,value_parser=["web-threejs"])]
        target: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Verify bundled projects, revision commits and signed evidence.
    Selftest,
    /// Run the MCP gateway over standard input and output.
    Mcp {
        #[arg(default_value = ".")]
        project_dir: PathBuf,
    },
    /// Build procedural assets with the Rust Forge kernel.
    Forge {
        #[command(subcommand)]
        command: ForgeCommand,
    },
}
#[derive(Subcommand)]
enum ForgeCommand {
    /// Print the built-in Forge recipes as JSON.
    Presets,
    /// Build a Forge recipe and write its GLB output.
    Build {
        #[arg(long, conflicts_with = "recipe", required_unless_present = "recipe")]
        preset: Option<String>,
        #[arg(long, conflicts_with = "preset", required_unless_present = "preset")]
        recipe: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 0)]
        lod: usize,
    },
}
#[derive(Clone, Copy, ValueEnum)]
enum Template {
    Kart,
    #[value(name = "platformer-2d")]
    Platformer2d,
    XrSpatial,
}
fn scaffold(root: &Path, t: Template) -> Result<()> {
    // Embed only the published template files, never local .heph credentials or builds.
    macro_rules! files {
        ($dir:literal, $($file:literal),+ $(,)?) => {
            &[$(($file,include_bytes!(concat!("../../../examples/",$dir,"/",$file)).as_slice())),+]
        };
    }
    let files: &[(&str, &[u8])] = match t {
        Template::Kart => files!(
            "kart-demo",
            "README.md",
            "behaviours/course_timer.ts",
            "behaviours/player_drive.ts",
            "heph.policy.json",
            "heph.project.json",
            "input/actions.json",
            "prefabs/player_kart.prefab.json",
            "scenes/main.scene.json",
            "tests/course_timer.hephspec.json",
            "tests/smoke.hephspec.json",
            "tests/smoke.inputs.json",
            "world/main.world.json",
        ),
        Template::Platformer2d => files!(
            "platformer-2d",
            "README.md",
            "behaviours/coin_collector.ts",
            "heph.policy.json",
            "heph.project.json",
            "input/actions.json",
            "scenes/main.scene.json",
            "tests/drop_and_collect.hephspec.json",
            "tests/smoke.inputs.json",
            "tilemaps/main.tilemap.json",
        ),
        Template::XrSpatial => files!(
            "xr-spatial-lab",
            "README.md",
            "behaviours/spatial_grab.ts",
            "heph.policy.json",
            "heph.project.json",
            "input/actions.json",
            "scenes/main.scene.json",
            "tests/grab_and_release.hephspec.json",
            "tests/xr_grab.inputs.json",
        ),
    };
    fs::create_dir_all(root)?;
    ensure!(
        root.read_dir()?.next().is_none(),
        "destination must be empty"
    );
    for (name, data) in files {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, data)?;
    }
    Ok(())
}
fn replay(p: &LoadedProject, ticks: u64, xr: bool) -> Result<Vec<Value>> {
    ensure!((1..=1000000).contains(&ticks), "ticks must be 1..1000000");
    let scene = p
        .scenes
        .get(p.start_scene())
        .context("missing start scene")?;
    let mut world = verify::load_world(p, scene).map_err(anyhow::Error::msg)?;
    let mut chain = vec![];
    for tick in 0..ticks {
        let mut frame = heph_sim::InputFrame::new(tick);
        if xr {
            let sample = frame.xr.get_or_insert_default();
            sample.seq = tick as u32;
            sample.tracking = 3;
            sample.head.get_or_insert_default().p = [0, 108134, tick as i32];
        }
        world.step(frame)?;
        chain.push(json!({"tick":world.tick(),"digest":heph_format::hex(&world.digest())}));
    }
    Ok(chain)
}
fn selftest() -> Result<Value> {
    let mut cases = vec![];
    for (name, template) in [
        ("3d", Template::Kart),
        ("2d", Template::Platformer2d),
        ("xr", Template::XrSpatial),
    ] {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        scaffold(root, template)?;
        let p = LoadedProject::load(root)?;
        let chain = replay(&p, 30, name == "xr")?;
        ensure!(
            chain == replay(&p, 30, name == "xr")?,
            "{name} digest mismatch"
        );
        let mut e = Engine::open(root)?;
        let seq = e.call("project.status", &json!({}))?["revision"]
            .as_u64()
            .unwrap();
        let result = e.call(
            "scene.patch",
            &json!({"ifRevision":seq,"ops":[{"op":"replace","path":"/name","value":"Selftest"}]}),
        )?;
        ensure!(result["revision"] == seq + 1, "commit failed");
        let report = e.call("check.run", &json!({}))?;
        ensure!(report["ok"] == true, "{name} check failed: {report}");
        let saved = e.call("evidence.get", &json!({"id":report["evidenceId"]}))?;
        ensure!(
            saved["evidence"]["id"] == report["evidenceId"],
            "evidence read failed"
        );
        cases.push(
            json!({"mode":name,"last":chain.last(),"revision":seq+1,"signatureVerified":true}),
        );
    }
    Ok(json!({"ok":true,"cases":cases}))
}
async fn run(cmd: Command) -> Result<i32> {
    let (v, code, compact) = match cmd {
        Command::New { dir, template } => {
            scaffold(&dir, template)?;
            (json!({"ok":true,"project":dir}), 0, true)
        }
        Command::Check {
            project_dir,
            json,
            evidence,
        } => {
            let project = LoadedProject::load(&project_dir)?;
            let r = verify::check_project(&project);
            let mut v = json!(r);
            v["ok"] = json!(r.clean());
            if let Some(path) = evidence {
                let mut ws = heph_workspace::Workspace::open(&project_dir)?;
                ensure!(
                    ws.scan_disk()? == *ws.tree(),
                    "disk does not match committed revision"
                );
                let bundle = heph_daemon::signed_check(
                    &mut ws,
                    &r,
                    "agent:heph",
                    &heph_daemon::session_id(),
                )?;
                use std::io::Write;
                fs::File::create_new(path)?.write_all(&serde_json::to_vec_pretty(&bundle)?)?;
                v["evidenceId"] = bundle["evidence"]["id"].clone();
            }
            (v, r.exit_code(), json)
        }
        Command::Test {
            project_dir,
            spec,
            json,
        } => {
            let project = LoadedProject::load(&project_dir)?;
            let spec = spec
                .map(|p| {
                    if p.is_file() {
                        Ok(p.canonicalize()?
                            .strip_prefix(project_dir.canonicalize()?)?
                            .to_string_lossy()
                            .into_owned())
                    } else {
                        Ok::<_, anyhow::Error>(p.to_string_lossy().into_owned())
                    }
                })
                .transpose()?;
            let v = heph_daemon::tests(&project, spec.as_deref())?;
            let code = v["exitCode"].as_i64().unwrap() as i32;
            (v, code, json)
        }
        Command::Replay {
            project_dir,
            ticks,
            verify,
        } => {
            let p = LoadedProject::load(project_dir)?;
            let chain = replay(&p, ticks, false)?;
            let ok = !verify || chain == replay(&p, ticks, false)?;
            (
                json!({"ok":ok,"verified":verify&&ok,"digests":chain}),
                if ok { 0 } else { 10 },
                true,
            )
        }
        Command::Serve {
            project_dir,
            port,
            studio,
        } => {
            let server = Server::bind(&project_dir, port, studio, true).await?;
            eprintln!(
                "Serving http://127.0.0.1:{} · credentials in .heph/daemon.json",
                server.credentials()["port"]
            );
            server.run().await?;
            return Ok(0);
        }
        Command::Export {
            project_dir, out, ..
        } => {
            let e = Engine::open(project_dir)?;
            (e.export(&json!({"outDir":out}), true)?, 0, true)
        }
        Command::Selftest => (selftest()?, 0, true),
        Command::Mcp { project_dir } => {
            heph_agent::run(&project_dir).await?;
            return Ok(0);
        }
        Command::Forge { command } => match command {
            ForgeCommand::Presets => {
                let presets = heph_forge::integration::presets();
                (serde_json::to_value(presets)?, 0, false)
            }
            ForgeCommand::Build {
                preset,
                recipe,
                out,
                lod,
            } => {
                ensure!((0..=2).contains(&lod), "lod must be 0, 1, or 2");
                let recipe = recipe
                    .map(|path| {
                        let source = fs::read_to_string(path)?;
                        heph_forge::ForgeRecipe::from_json(&source)
                            .map_err(|e| anyhow::anyhow!(e.to_string()))
                    })
                    .transpose()?;
                let output = heph_forge::integration::BuildRequest {
                    preset,
                    recipe,
                    lod,
                }
                .build()
                .map_err(|e| anyhow::anyhow!(e.to_string()))?;
                if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&out, &output.glb)?;
                let mut result = serde_json::to_value(output.metadata)?;
                result["out"] = json!(out);
                (result, 0, true)
            }
        },
    };
    if compact {
        println!("{v}")
    } else {
        println!("{}", serde_json::to_string_pretty(&v)?)
    }
    Ok(code)
}
#[tokio::main]
async fn main() {
    let cli = Cli::try_parse().unwrap_or_else(|e| {
        let _ = e.print();
        std::process::exit(if e.use_stderr() { 3 } else { 0 })
    });
    let code = run(cli.command).await.unwrap_or_else(|e| {
        eprintln!("{}", heph_daemon::error(&e));
        3
    });
    std::process::exit(code)
}

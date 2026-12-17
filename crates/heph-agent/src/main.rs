use std::path::PathBuf;
#[tokio::main]
async fn main() {
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    if first.as_deref() == Some("--version".as_ref()) {
        println!("heph-agent {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let path = if first.as_deref() == Some("--project".as_ref()) {
        args.next()
    } else {
        first
    };
    if let Err(e) = heph_agent::run(&PathBuf::from(path.unwrap_or_else(|| ".".into()))).await {
        eprintln!(
            "{}",
            serde_json::json!({"level":"error","logger":"heph-agent","msg":e.to_string()})
        );
        std::process::exit(3);
    }
}

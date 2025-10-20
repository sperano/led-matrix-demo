use axum::{routing::get, Router};
use clap::Parser;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser)]
#[command(name = "led-matrix-demo")]
#[command(about = "LED Matrix Demo Application")]
struct Args {
    #[arg(short, long)]
    version: bool,

    #[arg(short = 'P', long, default_value = "7619")]
    port: u16,
}

async fn ping() -> &'static str {
    "pong!\n"
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    if args.version {
        println!("{}", VERSION);
        return;
    }

    let app = Router::new().route("/ping", get(ping));

    let addr = format!("0.0.0.0:{}", args.port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();

    println!("Server listening on {}", addr);
    axum::serve(listener, app).await.unwrap();
}

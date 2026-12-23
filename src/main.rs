use sentinel::start_client;

const DISCORD_TOKEN: &str = dotenv::dotenv!("DISCORD_TOKEN");

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    start_client(DISCORD_TOKEN).await.unwrap();
}

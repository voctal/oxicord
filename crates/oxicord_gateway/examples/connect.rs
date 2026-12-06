use oxicord_api_types::v10::gateway::GatewayIntents;
use oxicord_gateway::{GatewayBuilder, GatewayEvent};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let token = std::env::var("TOKEN").expect("the TOKEN environment variable is not set");

    let intents = GatewayIntents::Guilds | GatewayIntents::GuildMessages;
    let mut gateway = GatewayBuilder::new(token, intents)
        .build()
        .expect("Failed to build gateway");

    while let Some((shard, event)) = gateway.next().await {
        match event {
            Ok(GatewayEvent::Dispatch(dispatch)) => println!("[{shard}] {}", dispatch.name()),
            Ok(_) => {}
            Err(error) if error.is_fatal() => break,
            Err(error) => eprintln!("[{shard}] {error}"),
        }
    }
}

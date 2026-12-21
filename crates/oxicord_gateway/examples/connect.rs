use oxicord_api_types::v10::gateway::{ApiGatewayBotInfo, GatewayIntents};
use oxicord_gateway::{GatewayBuilder, GatewayDispatchData, GatewayEvent};
use oxicord_rest::RestBuilder;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "oxicord_gateway=debug".into()),
        )
        .init();

    let token = std::env::var("TOKEN").expect("the TOKEN environment variable is not set");

    // Fetch the bot info and recommended shard configuration.
    let rest = RestBuilder::default().token(token.clone()).build();
    let bot_info: ApiGatewayBotInfo = rest
        .request()
        .get("/gateway/bot")
        .send()
        .await
        .expect("failed to fetch bot info");

    dbg!(&bot_info);

    // Create the gateway
    let intents = GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES;
    let mut gateway = GatewayBuilder::new(token, intents)
        .bot_info(&bot_info)
        .build()
        .expect("failed to build gateway");
    gateway.start().expect("failed to start gateway");

    while let Some((shard_id, event)) = gateway.next().await {
        match event {
            Ok(GatewayEvent::Dispatch(dispatch)) => match dispatch.data() {
                GatewayDispatchData::MessageCreate(event) => {
                    println!("[{shard_id}] message: {}", event.message.content)
                }
                _ => println!("[{shard_id}] {}", dispatch.name()),
            },
            Ok(_) => {}
            Err(error) => {
                eprintln!("[{shard_id}] {error}");

                if error.is_fatal() {
                    break;
                }
            }
        }
    }
}

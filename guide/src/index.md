---
layout: page
title: Rscord
titleTemplate: Discord API libraries for Rust
sidebar: false
outline: false
---

<script setup>
import Landing from "../.vitepress/theme/landing/Landing.vue";
</script>

<Landing>
<template #gateway>

```rust
use rscord::{client::ClientBuilder, interactions::SlashContext};
use rscord_api_types::v10::gateway::GatewayIntents;
use rscord_gateway::{GatewayDispatchData, GatewayEvent};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = ClientBuilder::new()
        .with_token(std::env::var("TOKEN")?)
        .with_intents(GatewayIntents::GUILDS)
        .build()
        .await?;
    client.gateway.start()?;

    while let Some((_, event)) = client.gateway.next().await {
        let GatewayEvent::Dispatch(dispatch) = event? else {
            continue;
        };

        if let GatewayDispatchData::InteractionCreate(interaction) = dispatch.data() {
            let context = SlashContext::new(interaction, &client.api)?;
            let hello = format!("Hello, {}!", context.user.username);

            context.reply_with(|r| r.content(hello)).await?;
        }
    }

    Ok(())
}
```

</template>
<template #http>

```rust
use http::HeaderMap;
use rscord_api_types::v10::interactions::{
    ApiInteraction, InteractionResponseType, InteractionType,
    RestCreateInteractionResponseBody as Response,
    RestInteractionResponseMessage as Message,
};
use rscord_builders::EmbedBuilder;
use rscord_interactions::{ExtractError, Verifier, verify_and_parse};

// Call this from any web framework, and send the response as JSON
pub fn handle(
    verifier: &Verifier,
    headers: &HeaderMap,
    body: &[u8],
) -> Result<Response, ExtractError> {
    // Fails if the request isn't signed by Discord
    let interaction: ApiInteraction = verify_and_parse(verifier, headers, body)?;

    if interaction.kind == InteractionType::Ping {
        return Ok(Response::new(InteractionResponseType::Pong));
    }

    let embed = EmbedBuilder::new()
        .title("Important message")
        .description("rscord is a cool crate (maybe)")
        .color(0xF74C00);

    Ok(Response::new(InteractionResponseType::ChannelMessageWithSource)
        .data(Message::new().embeds(vec![embed.build()])))
}
```

</template>
<template #script>

```rust
use rscord_api_types::v10::{
    channel::{ApiMessage, RestCreateMessageBody},
    routes::Route,
};
use rscord_formatters::{bold, hyperlink};
use rscord_rest::{RestBuilder, RestError};
use rscord_snowflake::ChannelId;

#[tokio::main]
async fn main() -> Result<(), RestError> {
    let token = std::env::var("TOKEN").expect("TOKEN is not set");
    let rest = RestBuilder::default().token(token).build();
    let channel_id = ChannelId::new(123456789012345678);

    let content = format!(
        "{} is live! {}",
        bold("v2.4.0"),
        hyperlink("Read the changelog", "https://example.com/changelog"),
    );

    let message: ApiMessage = rest
        .request()
        .post(Route::CreateMessage { channel_id })
        .json(&RestCreateMessageBody::new().content(content))
        .send()
        .await?;

    println!("Sent message {}", message.id);
    Ok(())
}
```

</template>
</Landing>

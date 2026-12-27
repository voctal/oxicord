# Creating a Discord application

Your bot needs an application on Discord.

## Create the application

1. Open the [Discord Developer Portal](https://discord.com/developers/applications).
2. Click **New Application**, and give it a name.

## Get the token

1. Open the **Bot** page.
2. Click **Reset Token**, and copy the token.

> [!CAUTION]
> The token gives full control of your bot. Never share it, and never commit it to Git. If it leaks, reset it fast.

## Choose the intents

Intents are the groups of events that your bot receives through the gateway. You will specify the ones you want in your bot's code, but three are **privileged**, and must be enabled on the **Bot** page if you need them:

| Intent          | Needed to                                                      |
| --------------- | -------------------------------------------------------------- |
| Server Members  | Receive member events, and list the members                    |
| Presence        | Receive the status and activities of the users                 |
| Message Content | Read the content of messages that don't mention or DM your bot |

None are needed for slash commands and interactions.

> [!IMPORTANT]
> Only enable the ones that you need.
> Each intent enabled means more CPU and memory usage, especially "Presence" which trigger a lot of events.

## Invite the bot

1. Create a server for your tests, if you don't have one.
2. In the Developer Portal, open the **OAuth2** page and find the **URL Generator**.
3. Select the `bot` and `applications.commands` scopes.
4. Select the permissions of your bot.
5. Open the generated URL, and choose your server.

The bot is now in your server.

<details>
<summary>Which permissions should I choose?</summary>

Only the ones that your bot uses. Avoid **Administrator**, because if your token leaks, the attacker gets full control of every server where your bot has it.

</details>

## Next

You are ready to [build your first app](../app/project-setup.md).

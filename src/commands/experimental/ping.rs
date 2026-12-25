use crate::{Context, Error};

/// Replies with "Pong!" if the bot is working.
#[poise::command(
    slash_command,
    prefix_command,
    category = "Experimental",
    description_localized("pt-BR", "Responde com \"Pong!\" se o bot estiver funcionando."),
    required_bot_permissions = "SEND_MESSAGES"
)]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    ctx.reply("Pong!").await?;
    Ok(())
}

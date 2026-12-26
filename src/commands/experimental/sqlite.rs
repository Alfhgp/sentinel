use crate::{Context, Error};
use sqlx::query;

/// Runs a query directly into the database and return if succeeded.
#[poise::command(
    slash_command,
    prefix_command,
    category = "Experimental",
    description_localized(
        "pt-BR",
        "Roda uma query no banco de dados e retorna se foi bem-sucedido ou não"
    ),
    required_bot_permissions = "SEND_MESSAGES"
)]
pub async fn sqlite(ctx: Context<'_>) -> Result<(), Error> {
    let pool = &ctx.data().pool;
    let result = query!("SELECT 1 + 1 as sum").fetch_one(pool).await?;

    ctx.reply(format!(
        "```sql\nSELECT 1 + 1 as sum\n```\nsum = {:?}",
        result.sum
    ))
    .await?;

    Ok(())
}

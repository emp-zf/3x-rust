use anyhow::Result;
use teloxide::prelude::*;
use teloxide::types::{BotCommand, Message};
use tracing::{error, info};

/// Simple command handler that matches message text.
async fn handle_message(bot: Bot, msg: Message) -> Result<()> {
    let Some(text) = msg.text() else {
        return Ok(());
    };

    match text {
        "/start" | "/help" => {
            bot.send_message(
                msg.chat.id,
                "3x-rust panel bot\n\nCommands:\n\
                 /status - Panel and proxy status\n\
                 /restart - Restart sing-box\n\
                 /traffic - Traffic statistics\n\
                 /backup - Create database backup",
            )
            .await?;
        }
        "/status" => {
            bot.send_message(msg.chat.id, "Panel: running\nsing-box: status unknown")
                .await?;
        }
        "/restart" => {
            bot.send_message(msg.chat.id, "Restarting sing-box...").await?;
        }
        "/traffic" => {
            bot.send_message(msg.chat.id, "Traffic statistics not yet implemented")
                .await?;
        }
        "/backup" => {
            bot.send_message(msg.chat.id, "Backup not yet implemented").await?;
        }
        _ => {
            bot.send_message(msg.chat.id, "Unknown command. Use /help").await?;
        }
    }

    Ok(())
}

/// Start the Telegram bot.
pub async fn start_bot(token: &str) -> Result<()> {
    let bot = Bot::new(token);

    bot.set_my_commands(vec![
        BotCommand::new("status", "Show panel and proxy status"),
        BotCommand::new("restart", "Restart sing-box"),
        BotCommand::new("traffic", "Show traffic statistics"),
        BotCommand::new("backup", "Create database backup"),
        BotCommand::new("help", "Show help message"),
    ])
    .await?;

    info!("Telegram bot started");

    let handler = dptree::entry().branch(
        dptree::filter_map(|msg: Message| Some(msg)).endpoint(handle_message),
    );

    Dispatcher::builder(bot, handler)
        .default_handler(|upd| async move {
            error!("Unhandled update: {:?}", upd);
        })
        .build()
        .dispatch()
        .await;

    Ok(())
}

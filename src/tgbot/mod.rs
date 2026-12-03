//! Telegram bot integration using teloxide.

use anyhow::Result;
use teloxide::prelude::*;
use teloxide::types::BotCommand;
use tracing::{error, info};

/// Start the Telegram bot with the given token.
pub async fn start_bot(token: &str) -> Result<()> {
    let bot = Bot::new(token);

    // Set bot commands
    bot.set_my_commands(vec![
        BotCommand::new("status", "Show panel and proxy status"),
        BotCommand::new("restart", "Restart sing-box"),
        BotCommand::new("traffic", "Show traffic statistics"),
        BotCommand::new("backup", "Create database backup"),
        BotCommand::new("help", "Show help message"),
    ])
    .await?;

    info!("Telegram bot started");

    // Simple command handler
    let handler = dptree::entry()
        .branch(dptree::case![Message::text("status")].endpoint(handle_status))
        .branch(dptree::case![Message::text("restart")].endpoint(handle_restart))
        .branch(dptree::case![Message::text("traffic")].endpoint(handle_traffic))
        .branch(dptree::case![Message::text("backup")].endpoint(handle_backup))
        .branch(dptree::case![Message::text("help")].endpoint(handle_help));

    let dispatcher = Dispatcher::builder(bot, handler)
        .default_handler(|upd| async move {
            error!("Unhandled update: {:?}", upd);
        })
        .build();

    dispatcher.dispatch().await;

    Ok(())
}

async fn handle_status(bot: Bot, msg: Message) -> Result<()> {
    // TODO: Fetch real status
    bot.send_message(msg.chat.id, "Panel: running\nsing-box: unknown")
        .await?;
    Ok(())
}

async fn handle_restart(bot: Bot, msg: Message) -> Result<()> {
    // TODO: Restart sing-box
    bot.send_message(msg.chat.id, "Restarting sing-box...")
        .await?;
    Ok(())
}

async fn handle_traffic(bot: Bot, msg: Message) -> Result<()> {
    // TODO: Fetch traffic stats
    bot.send_message(msg.chat.id, "Traffic statistics: not yet implemented")
        .await?;
    Ok(())
}

async fn handle_backup(bot: Bot, msg: Message) -> Result<()> {
    // TODO: Create backup
    bot.send_message(msg.chat.id, "Backup: not yet implemented")
        .await?;
    Ok(())
}

async fn handle_help(bot: Bot, msg: Message) -> Result<()> {
    bot.send_message(
        msg.chat.id,
        "Available commands:\n\
         /status - Panel and proxy status\n\
         /restart - Restart sing-box\n\
         /traffic - Traffic statistics\n\
         /backup - Create database backup\n\
         /help - This message",
    )
    .await?;
    Ok(())
}

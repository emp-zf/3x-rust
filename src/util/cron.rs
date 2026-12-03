//! Scheduled task manager using tokio-cron-scheduler.

use anyhow::Result;
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::info;

/// Initialize and start the cron scheduler with default jobs.
pub async fn start_scheduler(stats_interval_secs: u64, backup_interval_secs: u64) -> Result<JobScheduler> {
    let scheduler = JobScheduler::new().await?;

    // Traffic stats collection job
    let stats_job = Job::new_repeated_async(
        std::time::Duration::from_secs(stats_interval_secs),
        |_uuid, _lock| {
            Box::pin(async move {
                // TODO: Collect traffic stats from sing-box API
                // TODO: Store in database
            })
        },
    )?;
    scheduler.add(stats_job).await?;
    info!("Stats collection job scheduled (every {stats_interval_secs}s)");

    // Database backup job
    let backup_job = Job::new_repeated_async(
        std::time::Duration::from_secs(backup_interval_secs),
        |_uuid, _lock| {
            Box::pin(async move {
                // TODO: Create database backup
            })
        },
    )?;
    scheduler.add(backup_job).await?;
    info!("Backup job scheduled (every {backup_interval_secs}s)");

    scheduler.start().await?;
    info!("Cron scheduler started");

    Ok(scheduler)
}

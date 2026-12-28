//! What the watcher remembers between checks, in the tables `month_runs` and `month_checks`.

use laravel::db;
use laravel::time::Timestamp;

/// The months that need no run: the site has them, or a run was recorded for them.
pub async fn known_months() -> laravel::Result<Vec<String>> {
    db::query!("SELECT month FROM months UNION SELECT month FROM month_runs").select_as::<String>().await
}

/// False when another check was faster and has recorded the month already.
pub async fn record_found(month: &str, now: Timestamp) -> laravel::Result<bool> {
    let recorded = db::query!(
        "INSERT INTO month_runs (month, found_at) VALUES ({month}, {now})
         ON CONFLICT (month) DO NOTHING
         RETURNING month"
    )
    .insert_returning()
    .await?;
    Ok(recorded.is_some())
}

/// A month that was found but whose run could not be started, unless it was loaded by hand meanwhile.
pub async fn not_started() -> laravel::Result<Option<String>> {
    let row = db::query!(
        "SELECT month FROM month_runs
         WHERE started_at IS NULL AND month NOT IN (SELECT month FROM months)
         ORDER BY month LIMIT 1"
    )
    .select_one()
    .await?;
    row.map(|row| row.try_get("month")).transpose()
}

pub async fn record_start(month: &str, run: i64, now: Timestamp) -> laravel::Result<()> {
    db::query!("UPDATE month_runs SET started_at = {now}, run_id = {run} WHERE month = {month}")
        .update()
        .await?;
    Ok(())
}

/// Started, but without a number to ask about, so it counts as ended.
pub async fn record_unnamed_start(month: &str, now: Timestamp) -> laravel::Result<()> {
    db::query!(
        "UPDATE month_runs SET started_at = {now}, ended_at = {now}, conclusion = 'unknown' WHERE month = {month}"
    )
    .update()
    .await?;
    Ok(())
}

/// The month and the number of the run that has not ended.
pub async fn open() -> laravel::Result<Option<(String, i64)>> {
    let row = db::query!(
        "SELECT month, run_id FROM month_runs
         WHERE run_id IS NOT NULL AND ended_at IS NULL
         ORDER BY month LIMIT 1"
    )
    .select_one()
    .await?;
    row.map(|row| Ok((row.try_get("month")?, row.try_get("run_id")?))).transpose()
}

/// `now` is when the end was noticed.
pub async fn record_end(month: &str, conclusion: &str, now: Timestamp) -> laravel::Result<()> {
    db::query!("UPDATE month_runs SET ended_at = {now}, conclusion = {conclusion} WHERE month = {month}")
        .update()
        .await?;
    Ok(())
}

/// The languages in which the site has the month: those that are public, and those that are not.
pub async fn languages(month: &str) -> laravel::Result<(Vec<String>, Vec<String>)> {
    let rows =
        db::query!("SELECT lang, published FROM months WHERE month = {month} ORDER BY lang").select().await?;
    let (mut public, mut held) = (Vec::new(), Vec::new());
    for row in rows {
        let languages = if row.try_get("published")? { &mut public } else { &mut held };
        languages.push(row.try_get("lang")?);
    }
    Ok((public, held))
}

/// When the last good check ended.
pub async fn last_check() -> laravel::Result<Option<Timestamp>> {
    let row = db::query!("SELECT finished_at FROM month_checks WHERE id = 1").select_one().await?;
    Ok(row.map(|row| row.try_get("finished_at")).transpose()?.flatten())
}

pub async fn record_check(now: Timestamp) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO month_checks (id, finished_at) VALUES (1, {now})
         ON CONFLICT (id) DO UPDATE SET finished_at = excluded.finished_at"
    )
    .insert()
    .await?;
    Ok(())
}

/// Until when Wikimedia does not want to be asked.
pub async fn paused_until() -> laravel::Result<Option<Timestamp>> {
    let row = db::query!("SELECT wait_until FROM month_checks WHERE id = 1").select_one().await?;
    Ok(row.map(|row| row.try_get("wait_until")).transpose()?.flatten())
}

pub async fn pause_until(until: Timestamp) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO month_checks (id, wait_until) VALUES (1, {until})
         ON CONFLICT (id) DO UPDATE SET wait_until = excluded.wait_until"
    )
    .insert()
    .await?;
    Ok(())
}

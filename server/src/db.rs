//! SQLite liegt im persistenten /data-Volume. Ein DB-Job läuft im Blocking-Pool;
//! die kurzen Transaktionen blockieren keine async HTTP-Worker. Tokens werden
//! beim Eintragen atomar verbraucht, auch bei zwei gleichzeitigen Anfragen.
use crate::{ApiError, model::*};
use rusqlite::{Connection, OptionalExtension, params};
use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Clone)]
pub struct Database(Arc<Mutex<Connection>>);
impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, rusqlite::Error> {
        let conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.execute_batch("PRAGMA journal_mode=WAL;
            CREATE TABLE IF NOT EXISTS runs (
                token TEXT PRIMARY KEY, platform TEXT NOT NULL, difficulty TEXT NOT NULL,
                ruleset TEXT NOT NULL, started_at INTEGER NOT NULL, submitted INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS scores (
                id INTEGER PRIMARY KEY, name TEXT NOT NULL, platform TEXT NOT NULL,
                difficulty TEXT NOT NULL, elapsed_ms INTEGER NOT NULL,
                submitted_at INTEGER NOT NULL, ruleset TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS scores_rank ON scores(ruleset,platform,difficulty,elapsed_ms,id);
            CREATE INDEX IF NOT EXISTS scores_global_rank ON scores(ruleset,elapsed_ms,id);")?;
        Ok(Self(Arc::new(Mutex::new(conn))))
    }
    pub async fn run<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Connection) -> Result<T, ApiError> + Send + 'static,
    ) -> Result<T, ApiError> {
        let db = self.0.clone();
        tokio::task::spawn_blocking(move || {
            let mut connection = db.lock().map_err(|_| ApiError::internal())?;
            f(&mut connection)
        })
        .await
        .map_err(|_| ApiError::internal())?
    }
    pub async fn start(&self, input: StartRun, now: i64) -> Result<StartedRun, ApiError> {
        self.run(move |conn| {
            let tx = conn.transaction()?;
            tx.execute("DELETE FROM runs WHERE started_at < ?", [now - RUN_TTL_MS])?;
            let pending: i64 =
                tx.query_row("SELECT count(*) FROM runs WHERE submitted=0", [], |r| {
                    r.get(0)
                })?;
            if pending >= 10_000 {
                return Err(ApiError::too_many());
            }
            let token = uuid::Uuid::new_v4().simple().to_string();
            tx.execute(
                "INSERT INTO runs(token,platform,difficulty,ruleset,started_at) VALUES(?,?,?,?,?)",
                params![
                    token,
                    input.platform.as_str(),
                    input.difficulty.as_str(),
                    RULESET,
                    now
                ],
            )?;
            tx.commit()?;
            Ok(StartedRun { run_token: token })
        })
        .await
    }
    pub async fn submit(&self, input: SubmitScore, now: i64) -> Result<Entry, ApiError> {
        let name = validate_submission(&input)?;
        self.run(move|conn| {
            let tx=conn.transaction()?;
            let run:Option<(String,String,String,i64,bool)>=tx.query_row(
                "SELECT platform,difficulty,ruleset,started_at,submitted FROM runs WHERE token=?",
                [&input.run_token],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).optional()?;
            let Some((platform,difficulty,ruleset,started,used))=run else {return Err(ApiError::bad("Unbekannte Partie. Bitte eine neue Online-Partie starten."));};
            if used {return Err(ApiError::conflict("Diese Partie wurde bereits eingetragen."));}
            if now<started || now-started>RUN_TTL_MS {return Err(ApiError::bad("Die Partie ist abgelaufen. Bitte eine neue Partie starten."));}
            if input.elapsed_ms>(now-started) as u64+CLOCK_GRACE_MS {return Err(ApiError::bad("Spielzeit und Online-Startzeit passen nicht zusammen."));}
            tx.execute("INSERT INTO scores(name,platform,difficulty,elapsed_ms,submitted_at,ruleset) VALUES(?,?,?,?,?,?)",
                params![name,platform,difficulty,input.elapsed_ms as i64,now,ruleset])?;
            let id=tx.last_insert_rowid();
            tx.execute("UPDATE runs SET submitted=1 WHERE token=?",[&input.run_token])?;
            tx.commit()?;
            Ok(Entry{id,name,platform,difficulty,elapsed_ms:input.elapsed_ms,submitted_at:now,ruleset})
        }).await
    }
    pub async fn board(&self, query: BoardQuery) -> Result<Board, ApiError> {
        let platforms = selected(query.platform.as_deref(), &["browser", "desktop"])?;
        let difficulties = selected(query.difficulty.as_deref(), &["easy", "normal", "hard"])?;
        if !(1..=100).contains(&query.limit) {
            return Err(ApiError::bad("Seitengröße muss zwischen 1 und 100 liegen."));
        }
        self.run(move|conn| {
            // Flags bleiben SQL-Parameter. Vom Client kommt kein SQL-Fragment.
            let filters=params![RULESET,platforms[0],platforms[1],difficulties[0],difficulties[1],difficulties[2]];
            let total:i64=conn.query_row("SELECT count(*) FROM scores WHERE ruleset=?1
                AND ((?2 AND platform='browser') OR (?3 AND platform='desktop'))
                AND ((?4 AND difficulty='easy') OR (?5 AND difficulty='normal') OR (?6 AND difficulty='hard'))",filters,|r|r.get(0))?;
            let mut statement=conn.prepare("SELECT id,name,platform,difficulty,elapsed_ms,submitted_at,ruleset FROM scores WHERE ruleset=?1
                AND ((?2 AND platform='browser') OR (?3 AND platform='desktop'))
                AND ((?4 AND difficulty='easy') OR (?5 AND difficulty='normal') OR (?6 AND difficulty='hard'))
                ORDER BY elapsed_ms ASC,id ASC LIMIT ?7 OFFSET ?8")?;
            let entries=statement.query_map(params![RULESET,platforms[0],platforms[1],difficulties[0],difficulties[1],difficulties[2],query.limit,query.offset],|r|Ok(Entry{
                id:r.get(0)?,name:r.get(1)?,platform:r.get(2)?,difficulty:r.get(3)?,elapsed_ms:r.get::<_,i64>(4)? as u64,submitted_at:r.get(5)?,ruleset:r.get(6)?
            }))?.collect::<Result<Vec<_>,_>>()?;
            Ok(Board{entries,total:total as u64,offset:query.offset,limit:query.limit})
        }).await
    }
}
fn validate_submission(input: &SubmitScore) -> Result<String, ApiError> {
    let name = input.name.trim();
    if !(2..=24).contains(&name.chars().count())
        || !name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '_' | '-' | '.'))
    {
        return Err(ApiError::bad(
            "Name: 2–24 Zeichen, Buchstaben/Ziffern, Leerzeichen, Punkt, _ oder -.",
        ));
    }
    if input.run_token.len() != 32 || !input.run_token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ApiError::bad("Ungültiger Partie-Token."));
    }
    if !(MIN_DURATION_MS..=MAX_DURATION_MS).contains(&input.elapsed_ms) {
        return Err(ApiError::bad(
            "Ungültige Spielzeit (1 Sekunde bis 6 Stunden).",
        ));
    }
    Ok(name.to_string())
}

fn selected(input: Option<&str>, allowed: &[&str]) -> Result<Vec<bool>, ApiError> {
    let Some(input) = input else {
        return Ok(vec![true; allowed.len()]);
    };
    let mut selected = vec![false; allowed.len()];
    if input.is_empty() {
        return Ok(selected);
    }
    for value in input.split(',') {
        let Some(index) = allowed.iter().position(|allowed| *allowed == value.trim()) else {
            return Err(ApiError::bad(
                "Ungültiger Plattform- oder Schwierigkeitsfilter.",
            ));
        };
        selected[index] = true;
    }
    Ok(selected)
}

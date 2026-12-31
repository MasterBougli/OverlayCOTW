use rusqlite::{Connection, params};
use std::path::Path;
pub struct History(Connection);
impl History {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let c = Connection::open(path)?;
        c.execute_batch("CREATE TABLE IF NOT EXISTS events(id INTEGER PRIMARY KEY, created TEXT DEFAULT CURRENT_TIMESTAMP, profile TEXT, reserve INTEGER, kind TEXT, count INTEGER);")?;
        Ok(Self(c))
    }
    pub fn record(
        &self,
        profile: &str,
        reserve: u32,
        kind: &str,
        count: usize,
    ) -> rusqlite::Result<()> {
        if count > 0 {
            self.0.execute(
                "INSERT INTO events(profile,reserve,kind,count) VALUES(?1,?2,?3,?4)",
                params![profile, reserve, kind, count as i64],
            )?;
        }
        Ok(())
    }
    pub fn rows(&self) -> rusqlite::Result<Vec<String>> {
        let mut s = self
            .0
            .prepare("SELECT created,reserve,kind,count FROM events ORDER BY id DESC LIMIT 200")?;
        s.query_map([], |r| {
            Ok(format!(
                "{} · {} · {} ×{}",
                r.get::<_, String>(0)?,
                cotw_core::reserve_name(r.get(1)?),
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?
            ))
        })?
        .collect()
    }
}

//! Read only the active renderer's sidebar width, off the AppKit thread.
use rusqlite::{Connection, OpenFlags};
use std::{path::PathBuf, time::SystemTime};

pub const DEFAULT_WIDTH: usize = 260;

fn read_width(db: &Connection) -> rusqlite::Result<usize> {
    let width: Option<f64> = db.query_row(
        "SELECT (SELECT CAST(value AS REAL) FROM settings
          WHERE key = 'sidebar-width' AND scope = 'electron-owner-atoms:' ||
            (SELECT json_extract(value, '$') FROM settings
             WHERE scope = 'global' AND key = 'electron-renderer-content-owner'))",
        [],
        |row| row.get(0),
    )?;
    Ok(width
        .filter(|w| w.is_finite() && *w > 0.0)
        .map_or(DEFAULT_WIDTH, |w| w.clamp(240.0, 520.0).round() as usize))
}

#[derive(Default)]
pub struct WidthReader {
    owner: Option<String>,
    last_change: Option<(SystemTime, Option<SystemTime>)>,
}

impl WidthReader {
    pub fn changed_width(&mut self) -> Option<(usize, bool)> {
        let home = std::env::var_os("CODEX_HOME")
            .map(PathBuf::from)
            .or_else(|| dirs::home_dir().map(|home| home.join(".codex")))?;
        let path = home.join(".codex-global-state.sqlite");
        // WAL commits need not touch the main database until checkpoint.
        let modified = (
            path.metadata().ok()?.modified().ok()?,
            home.join(".codex-global-state.sqlite-wal")
                .metadata()
                .and_then(|m| m.modified())
                .ok(),
        );
        if self.last_change == Some(modified) {
            return None;
        }
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
        db.busy_timeout(std::time::Duration::ZERO).ok()?;
        // A busy database should retry on the next tick, retaining the last good width.
        let tx = db.unchecked_transaction().ok()?;
        let width = read_width(&tx).ok()?;
        let owner: Option<String> = tx.query_row(
            "SELECT (SELECT value FROM settings WHERE scope='global' AND key='electron-renderer-content-owner')",
            [], |row| row.get(0),
        ).ok()?;
        let switched = self.owner.is_some() && self.owner != owner;
        self.owner = owner;
        self.last_change = Some(modified);
        Some((width, switched))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_resizes_and_account_switches() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            r#"CREATE TABLE settings(scope TEXT, key TEXT, value TEXT);
            INSERT INTO settings VALUES
            ('global','electron-renderer-content-owner','"a"'),
            ('electron-owner-atoms:a','sidebar-width','335.12109375'),
            ('electron-owner-atoms:b','sidebar-width','290');"#,
        )
        .unwrap();
        assert_eq!(read_width(&db).unwrap(), 335);
        db.execute(
            "UPDATE settings SET value='240' WHERE scope='electron-owner-atoms:a'",
            [],
        )
        .unwrap();
        assert_eq!(read_width(&db).unwrap(), 240);
        db.execute("UPDATE settings SET value='\"b\"' WHERE scope='global'", [])
            .unwrap();
        assert_eq!(read_width(&db).unwrap(), 290);
        db.execute("DELETE FROM settings WHERE scope='global'", [])
            .unwrap();
        assert_eq!(read_width(&db).unwrap(), DEFAULT_WIDTH);
    }
}

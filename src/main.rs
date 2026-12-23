use anyhow::{Result, ensure};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("{}", include_str!("../README.md"));
        return Ok(());
    }
    run(&args)
}

use rusqlite::{Connection, params};
use std::{fs, io::Write, path::Path};
fn save(c: &Connection, p: &str) -> Result<i64> {
    let m = fs::symlink_metadata(p)?;
    ensure!(
        m.is_file() && m.len() <= 16 << 20,
        "expected a regular file up to 16 MiB"
    );
    let data = fs::read(p)?;
    c.execute(
        "INSERT INTO versions(path,data) VALUES(?,?)",
        params![p, data],
    )?;
    Ok(c.last_insert_rowid())
}
fn restore(c: &Connection, p: &str, id: i64) -> Result<()> {
    let bytes: Vec<u8> = c.query_row(
        "SELECT data FROM versions WHERE path=? AND id=?",
        params![p, id],
        |r| r.get(0),
    )?;
    let mut t = tempfile::NamedTempFile::new_in(Path::new(p).parent().unwrap())?;
    if Path::new(p).try_exists()? {
        println!("Recovery point #{}", save(c, p)?);
        t.as_file()
            .set_permissions(fs::metadata(p)?.permissions())?
    }
    t.write_all(&bytes)?;
    t.as_file().sync_all()?;
    t.persist(p)?;
    Ok(())
}
fn init(c: &Connection) -> Result<()> {
    c.execute_batch("CREATE TABLE IF NOT EXISTS versions(id INTEGER PRIMARY KEY,path TEXT,data BLOB,stamp TEXT DEFAULT CURRENT_TIMESTAMP)")?;
    Ok(())
}
fn run(a: &[String]) -> Result<()> {
    ensure!(a.len() >= 2, "pass a command and path");
    let f = Path::new(&a[1]);
    let parent = f.parent().unwrap_or(Path::new("."));
    let path = if parent.as_os_str().is_empty() {
        std::env::current_dir()?
    } else {
        parent.canonicalize()?
    }
    .join(f.file_name().ok_or(anyhow::anyhow!("missing filename"))?);
    ensure!(
        !path.starts_with(std::env::current_dir()?.join(".timeline.db"))
            && !path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(".timeline.db"),
        "reserved database"
    );
    let p = path
        .to_str()
        .ok_or(anyhow::anyhow!("requires UTF-8 path"))?;
    let c = Connection::open(".timeline.db")?;
    init(&c)?;
    match a[0].as_str() {
        "save" => println!("Saved #{}", save(&c, p)?),
        "history" => {
            let mut s = c.prepare(
                "SELECT id,stamp,length(data) FROM versions WHERE path=? ORDER BY id DESC",
            )?;
            let mut rows = s.query([p])?;
            while let Some(r) = rows.next()? {
                println!(
                    "#{}  {} UTC   {} bytes",
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?
                )
            }
        }
        "restore" if a.len() == 3 => restore(&c, p, a[2].parse()?)?,
        _ => anyhow::bail!("see --help"),
    };
    Ok(())
}
#[test]
fn undo_twice() -> Result<()> {
    let d = tempfile::tempdir()?;
    let f = d.path().join("a");
    let p = f.to_str().unwrap();
    let c = Connection::open_in_memory()?;
    init(&c)?;
    fs::write(p, "A")?;
    save(&c, p)?;
    fs::write(p, "B")?;
    restore(&c, p, 1)?;
    assert_eq!(fs::read(p)?, b"A");
    fs::remove_file(p)?;
    restore(&c, p, 2)?;
    assert_eq!(fs::read(p)?, b"B");
    assert!(restore(&c, "wrong", 1).is_err());
    Ok(())
}

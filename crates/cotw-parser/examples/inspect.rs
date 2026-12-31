use std::path::PathBuf;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(std::env::args_os().nth(1).ok_or("Dossier attendu")?);
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir)?.flatten() {
        let n = e.file_name();
        let n = n.to_string_lossy();
        if let Some(id) = n
            .strip_prefix("animal_population_")
            .and_then(|n| n.parse::<u32>().ok())
        {
            out.push(cotw_parser::read(&e.path(), id)?);
        }
    }
    out.sort_by_key(|p| p.reserve);
    println!("{}", serde_json::to_string(&out)?);
    Ok(())
}

//! Embed the same coach packs that web/voices-index.ts serves in the browser.
use serde_json::{json, Value};
use std::{
    env,
    fmt::Write,
    fs, io,
    path::{Path, PathBuf},
};

fn entries(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths = fs::read_dir(dir)?
        .map(|e| e.map(|item| item.path()))
        .collect::<io::Result<Vec<_>>>()?;
    paths.retain(|p| {
        p.file_name()
            .is_some_and(|n| !n.to_string_lossy().starts_with(['.', '_']))
    });
    paths.sort();
    Ok(paths)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new("../web/public/voices");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut packs = Vec::new();
    let mut src = String::from("static CLIPS: &[(&str,&[u8])] = &[\n");
    for dir in entries(root)?.into_iter().filter(|p| p.is_dir()) {
        let id = dir.strip_prefix(root)?.to_string_lossy();
        let meta = dir.join("pack.json");
        let mut pack: Value = if meta.exists() {
            serde_json::from_slice(&fs::read(meta)?)?
        } else {
            json!({})
        };
        let mut paths = Vec::new();
        for p in entries(&dir)? {
            if p.is_dir() {
                paths.extend(entries(&p)?);
            } else {
                paths.push(p);
            }
        }
        let mut files = Vec::new();
        for path in paths
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("mp3")))
        {
            let name = path
                .strip_prefix(&dir)?
                .to_string_lossy()
                .replace('\\', "/");
            let url = format!("voices/{id}/{name}");
            writeln!(
                src,
                "({url:?},include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {:?}))),",
                format!("/../web/public/{url}")
            )?;
            files.push(name);
        }
        pack["id"] = json!(id);
        pack["files"] = json!(files);
        packs.push(pack);
    }
    let index = json!({"packs":packs}).to_string();
    writeln!(src, "];\nconst INDEX:&str = {index:?};")?;
    fs::write(PathBuf::from(env::var("OUT_DIR")?).join("voices.rs"), src)?;
    Ok(())
}

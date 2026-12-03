use anyhow::Result;
use walkdir::WalkDir;

/// Local-first tools. They never leave the machine except through the chat API.
pub fn read_file(path: &str) -> Result<String> {
    let text = std::fs::read_to_string(path)?;
    if text.len() > 12000 { Ok(format!("{}...\n[truncated]", &text[..12000])) } else { Ok(text) }
}

pub fn list_files(path: &str) -> Result<String> {
    let mut out = Vec::new();
    for e in WalkDir::new(path).max_depth(2).into_iter().filter_map(|e| e.ok()) {
        let p = e.path().display().to_string();
        if p.contains("/.git/") || p.contains("/node_modules/") || p.contains("/target/") { continue; }
        out.push(p);
        if out.len() > 200 { break; }
    }
    Ok(out.join("\n"))
}

pub fn search_code(query: &str, path: &str) -> Result<String> {
    let mut hits = Vec::new();
    let base = std::path::Path::new(path);
    for e in WalkDir::new(base).into_iter().filter_map(|e| e.ok()) {
        if !e.file_type().is_file() { continue; }
        let p = e.path();
        if let Ok(text) = std::fs::read_to_string(p) {
            for (i, line) in text.lines().enumerate() {
                if line.to_lowercase().contains(&query.to_lowercase()) {
                    hits.push(format!("{}:{}: {}", p.display(), i + 1, line.trim()));
                    if hits.len() > 60 { break; }
                }
            }
        }
        if hits.len() > 60 { break; }
    }
    Ok(if hits.is_empty() { "No matches.".to_string() } else { hits.join("\n") })
}

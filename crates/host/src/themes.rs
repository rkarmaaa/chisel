//! The user's own themes: plain CSS files in `.chisel/themes`. Only the editor reads them.

use chisel_core::say;
use crate::startup;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn folder() -> Result<PathBuf, String> {
    Ok(startup::home()?.join("themes"))
}

/// Replaces a file in one step, so that a crash or a power cut leaves the old one or the new one.
pub fn write(path: &Path, text: &str) -> std::io::Result<()> {
    let new = path.with_extension("css.new");
    std::fs::write(&new, text)?;
    std::fs::File::open(&new).and_then(|f| f.sync_all()).ok();
    std::fs::rename(&new, path)
}

pub fn list() -> Value {
    list_in(&folder().unwrap_or_default())
}

pub fn save(m: &Value) -> Result<String, String> {
    save_in(&folder()?, m)
}

pub fn delete(m: &Value) -> Result<String, String> {
    delete_in(&folder()?, m)
}

fn list_in(folder: &Path) -> Value {
    let mut all: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let file = e.file_name().into_string().ok()?;
            let css = file.ends_with(".css").then(|| std::fs::read_to_string(e.path()).ok())??;
            Some(json!({ "file": file, "css": css }))
        })
        .collect();
    all.sort_by_key(|t| t["file"].as_str().unwrap_or("").to_lowercase());
    json!(all)
}

/// Writes over `file`, or makes a new one named after the theme. Returns the file's name.
fn save_in(folder: &Path, m: &Value) -> Result<String, String> {
    let css = m["css"].as_str().ok_or_else(|| say!("The style is missing", "Manca lo stile"))?;
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let file = match m["file"].as_str() {
        Some(f) => existing(folder, f)?,
        None => {
            let name = slug(m["name"].as_str().unwrap_or(""));
            (1..)
                .map(|n| if n == 1 { format!("{name}.css") } else { format!("{name}-{n}.css") })
                .find(|f| !folder.join(f).exists())
                .unwrap()
        }
    };
    write(&folder.join(&file), css).map_err(|e| say!("I can't save the theme: {e}", "Non riesco a salvare il tema: {e}"))?;
    Ok(file)
}

fn delete_in(folder: &Path, m: &Value) -> Result<String, String> {
    let file = existing(folder, m["file"].as_str().unwrap_or(""))?;
    std::fs::remove_file(folder.join(&file)).map_err(|e| say!("I can't delete the theme: {e}", "Non riesco a eliminare il tema: {e}"))?;
    Ok(file)
}

/// Only names that are in the folder count, so none can lead elsewhere.
fn existing(folder: &Path, file: &str) -> Result<String, String> {
    let found = std::fs::read_dir(folder).into_iter().flatten().flatten().any(|e| e.file_name().to_str() == Some(file));
    if found && file.ends_with(".css") { Ok(file.into()) } else { Err(say!("This theme is gone", "Questo tema non c'è più")) }
}

fn slug(name: &str) -> String {
    let words: String = name.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).take(60).collect();
    let words = words.split('-').filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-");
    // Windows keeps a few names for devices, such as “con” and “nul”.
    if words.len() < 5 { format!("tema-{words}").trim_end_matches('-').into() } else { words }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn themes_are_saved_updated_and_deleted() {
        let folder = std::env::temp_dir().join(format!("chisel-themes-{}", std::process::id()));
        let save = |m: Value| save_in(&folder, &m);
        assert_eq!(list_in(&folder), json!([]));
        assert_eq!(save(json!({ "name": "Blu è Bello!", "css": "a" })).unwrap(), "blu-è-bello.css");
        assert_eq!(save(json!({ "name": "blu è bello", "css": "b" })).unwrap(), "blu-è-bello-2.css");
        assert_eq!(save(json!({ "name": "../con", "css": "c" })).unwrap(), "tema-con.css");
        assert_eq!(save(json!({ "name": "", "css": "d" })).unwrap(), "tema.css");
        save(json!({ "file": "blu-è-bello.css", "css": "new" })).unwrap();
        assert!(save(json!({ "file": "../style.css", "css": "x" })).is_err());
        assert!(delete_in(&folder, &json!({ "file": "..\\style.css" })).is_err());
        delete_in(&folder, &json!({ "file": "tema.css" })).unwrap();
        let all = list_in(&folder);
        assert_eq!(all.as_array().unwrap().len(), 3);
        assert!(all.as_array().unwrap().contains(&json!({ "file": "blu-è-bello.css", "css": "new" })));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}

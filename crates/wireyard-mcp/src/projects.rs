//! The one folder the server may read and write circuit files in.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

const MAX_LISTED: usize = 500;
const MAX_DEPTH: usize = 4;

#[derive(Debug)]
pub struct Projects {
    root: PathBuf,
}

impl Projects {
    /// The folder doesn't have to exist yet.
    pub fn new(root: &Path) -> io::Result<Projects> {
        Ok(Projects {
            root: std::path::absolute(root)?,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Turns a path from a client into a file path. Only relative paths to
    /// `.wyc` files that stay inside the folder are accepted.
    pub fn resolve(&self, path: &str) -> Result<PathBuf, String> {
        let relative = Path::new(path);
        if relative.extension().is_none_or(|e| e != "wyc") {
            return Err(format!("`{path}` is not a .wyc file"));
        }
        if !relative
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
        {
            return Err(format!(
                "`{path}` must be a relative path inside the projects folder, without `..`"
            ));
        }
        let full = self.root.join(relative);
        // Until the first save there may be no folder, and so nothing in it.
        let Ok(root) = self.root.canonicalize() else {
            return Ok(full);
        };
        // A symlink inside the folder could still lead out of it.
        let existing = full.ancestors().find(|p| p.exists()).unwrap_or(&self.root);
        match existing.canonicalize() {
            Ok(real) if real.starts_with(&root) => Ok(full),
            _ => Err(format!("`{path}` leads outside the projects folder")),
        }
    }

    /// Paths of the `.wyc` files in the folder, relative to it, skipping
    /// hidden folders and build output.
    pub fn list(&self) -> Vec<String> {
        let mut found = Vec::new();
        self.walk(&self.root, 0, &mut found);
        found.sort();
        found
    }

    fn walk(&self, dir: &Path, depth: usize, found: &mut Vec<String>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            if found.len() >= MAX_LISTED {
                return;
            }
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                let skip = name.starts_with('.') || name == "target" || name == "node_modules";
                if !skip && depth < MAX_DEPTH {
                    self.walk(&path, depth + 1, found);
                }
            } else if kind.is_file()
                && path.extension().is_some_and(|e| e == "wyc")
                && let Ok(relative) = path.strip_prefix(&self.root)
            {
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn projects(test: &str) -> (Projects, PathBuf) {
        let dir = std::env::temp_dir().join(format!("wireyard-mcp-{test}-{}", std::process::id()));
        fs::create_dir_all(dir.join("nested")).unwrap();
        (Projects::new(&dir).unwrap(), dir)
    }

    #[test]
    fn accepts_wyc_files_inside_the_folder() {
        let (projects, dir) = projects("inside");
        assert!(projects.resolve("door.wyc").is_ok());
        assert!(projects.resolve("nested/door.wyc").is_ok());
        assert!(projects.resolve("new/door.wyc").is_ok());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn works_before_the_folder_exists() {
        let dir = std::env::temp_dir().join(format!("wireyard-mcp-new-{}", std::process::id()));
        let projects = Projects::new(&dir).unwrap();
        assert!(projects.list().is_empty());
        assert_eq!(projects.resolve("door.wyc").unwrap(), dir.join("door.wyc"));
        assert!(projects.resolve("../door.wyc").is_err());
    }

    #[test]
    fn refuses_paths_that_leave_the_folder() {
        let (projects, dir) = projects("outside");
        for path in [
            "../door.wyc",
            "nested/../../door.wyc",
            "/door.wyc",
            "door.toml",
            "door",
        ] {
            assert!(projects.resolve(path).is_err(), "{path}");
        }
        fs::remove_dir_all(dir).unwrap();
    }
}

//! Descubrimiento de proyecto para `GET /api/project` (OpenCode 2.4.3).
//!
//! Fuente TS: `Project.fromDirectory()`. En v1 vivía en packages/opencode/src/project/project.ts; en 2.x se
//! mueve a packages/core/src/project*.ts (ruta del documento maestro, SIN verificar por mí).
//! Comportamiento leído en PRs/issues de upstream (no en el tag v2.4.3):
//!   - Sin repo git                       -> proyecto "global": id "global", worktree "/" (issue #15719, PR #23220).
//!   - git init sin commits               -> también "global" y el worktree sigue siendo "/" (PR #23220).
//!   - sandbox  = `git rev-parse --show-toplevel`
//!   - common   = `git rev-parse --git-common-dir` (relativo al cwd; se resuelve contra él)
//!   - worktree = common == sandbox ? sandbox : (core.bare ? sandbox : dirname(common))   (PR #25860)
//!   - id       = contenido de `<common>/opencode` si existe; si no, raíz de
//!                `git rev-list --max-parents=0 --all` y se escribe en `<common>/opencode` (issue #16995).
//!   - `sandboxes` solo recibe worktrees enlazados, no clones independientes (PR #40599). No se calcula aquí.
//!
//! ◐ Pendiente de verificar en el tag v2.4.3: (a) cuál de varias raíces se elige (aquí: la menor, ordenada);
//!   (b) si 2.4.3 ya deriva el id del directorio (PR #23866 estaba abierto); (c) el `sandbox` del proyecto
//!   global ("/" aquí, issue #15719); (d) los demás campos de la fila `project` (time, name, icon...).
//!
//! Requisitos: `tokio` con features `process`, `fs` y, para los tests, `macros` + `rt`. Estado: NO compilado.
//! No bloquea el runtime: todo es `tokio::process` / `tokio::fs`.

use std::path::{Path, PathBuf};
use tokio::process::Command;

pub const GLOBAL_ID: &str = "global";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInfo {
    pub id: String,
    pub worktree: PathBuf,
    pub sandbox: PathBuf,
    /// `Some("git")` si hay repositorio con commits; `None` para el proyecto global.
    pub vcs: Option<&'static str>,
}

impl ProjectInfo {
    pub fn global() -> Self {
        Self {
            id: GLOBAL_ID.to_string(),
            worktree: PathBuf::from("/"),
            sandbox: PathBuf::from("/"),
            vcs: None,
        }
    }
}

async fn git(cwd: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .kill_on_drop(true)
        .output()
        .await
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn resolve_git_path(base: &Path, p: &str) -> PathBuf {
    let pb = Path::new(p);
    if pb.is_absolute() {
        pb.to_path_buf()
    } else {
        base.join(pb)
    }
}

/// Elige el id a partir de las raíces del historial (una por línea): la menor, ordenada.
pub fn pick_root(output: &str) -> Option<String> {
    let mut roots: Vec<&str> = output.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    roots.sort_unstable();
    roots.first().map(|s| s.to_string())
}

/// worktree = common == sandbox ? sandbox : (bare ? sandbox : dirname(common))
pub fn compute_worktree(sandbox: &Path, common: &Path, is_bare: bool) -> PathBuf {
    if common == sandbox || is_bare {
        sandbox.to_path_buf()
    } else {
        common
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| sandbox.to_path_buf())
    }
}

pub async fn from_directory(dir: &Path) -> ProjectInfo {
    let Some(top) = git(dir, &["rev-parse", "--show-toplevel"]).await else {
        return ProjectInfo::global();
    };
    let sandbox = PathBuf::from(top);

    let Some(common_raw) = git(dir, &["rev-parse", "--git-common-dir"]).await else {
        return ProjectInfo::global();
    };
    let common = resolve_git_path(dir, &common_raw);

    let is_bare = git(dir, &["config", "--bool", "core.bare"]).await.as_deref() == Some("true");
    let worktree = compute_worktree(&sandbox, &common, is_bare);

    let cache = common.join("opencode");
    let cached = tokio::fs::read_to_string(&cache)
        .await
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let id = match cached {
        Some(id) => id,
        None => {
            let Some(listing) = git(dir, &["rev-list", "--max-parents=0", "--all"]).await else {
                return ProjectInfo::global();
            };
            let Some(id) = pick_root(&listing) else {
                return ProjectInfo::global(); // git init sin commits
            };
            let _ = tokio::fs::write(&cache, &id).await; // caché best-effort, como upstream
            id
        }
    };

    ProjectInfo {
        id,
        worktree,
        sandbox,
        vcs: Some("git"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_root_takes_smallest() {
        assert_eq!(pick_root("bbb\naaa\n\n"), Some("aaa".to_string()));
        assert_eq!(pick_root("\n"), None);
    }

    #[test]
    fn worktree_rules() {
        let s = Path::new("/repo");
        assert_eq!(compute_worktree(s, Path::new("/repo/.git"), false), PathBuf::from("/repo"));
        assert_eq!(compute_worktree(s, Path::new("/repo.git"), true), PathBuf::from("/repo"));
        assert_eq!(compute_worktree(s, Path::new("/repo"), false), PathBuf::from("/repo"));
        // worktree enlazado: common apunta al .git del repo principal
        let linked = Path::new("/wt/feature");
        assert_eq!(compute_worktree(linked, Path::new("/main/.git"), false), PathBuf::from("/main"));
    }

    #[test]
    fn global_is_slash() {
        let g = ProjectInfo::global();
        assert_eq!(g.id, "global");
        assert_eq!(g.worktree, PathBuf::from("/"));
    }

    #[tokio::test]
    async fn non_git_dir_is_global() {
        let d = std::env::temp_dir().join(format!("oc-proj-nogit-{}", std::process::id()));
        tokio::fs::create_dir_all(&d).await.unwrap();
        let p = from_directory(&d).await;
        // Si /tmp estuviera dentro de un repo git este test no aplica.
        assert_eq!(p.id, GLOBAL_ID);
        let _ = tokio::fs::remove_dir_all(&d).await;
    }

    #[tokio::test]
    async fn git_repo_with_commit_gets_root_id_and_cache() {
        let d = std::env::temp_dir().join(format!("oc-proj-git-{}", std::process::id()));
        tokio::fs::create_dir_all(&d).await.unwrap();
        let run = |args: Vec<&'static str>| {
            let d = d.clone();
            async move { git(&d, &args).await }
        };
        if run(vec!["init", "-q"]).await.is_none() {
            return; // sin git en el entorno
        }
        tokio::fs::write(d.join("a.txt"), "x").await.unwrap();
        run(vec!["add", "."]).await;
        run(vec![
            "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "init",
        ])
        .await;
        let p = from_directory(&d).await;
        assert_ne!(p.id, GLOBAL_ID);
        assert_eq!(p.vcs, Some("git"));
        assert!(tokio::fs::read_to_string(d.join(".git").join("opencode")).await.is_ok());
        let _ = tokio::fs::remove_dir_all(&d).await;
    }
}

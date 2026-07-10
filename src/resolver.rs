use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    pub input: PathBuf,
    pub target: PathBuf,
    pub hops: usize,
    pub chain: Vec<PathBuf>,
}

#[derive(Debug)]
pub enum ResolveError {
    NotFound(PathBuf),
    Cycle { chain: Vec<PathBuf>, repeat: PathBuf },
    TooDeep { limit: usize, path: PathBuf },
    Io { path: PathBuf, source: io::Error },
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolveError::NotFound(path) => write!(f, "path not found: {}", path.display()),
            ResolveError::Cycle { chain, repeat } => {
                write!(f, "symlink cycle at {}", repeat.display())?;
                for path in chain {
                    write!(f, " -> {}", path.display())?;
                }
                Ok(())
            }
            ResolveError::TooDeep { limit, path } => {
                write!(f, "hop limit {} reached at {}", limit, path.display())
            }
            ResolveError::Io { path, source } => write!(f, "{}: {}", path.display(), source),
        }
    }
}

impl std::error::Error for ResolveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ResolveError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

pub fn resolve_chain(path: &Path, max_hops: usize) -> Result<Resolution, ResolveError> {
    let input = path.to_path_buf();
    let mut current = normalize(path);
    let mut chain = Vec::new();
    let mut seen = HashSet::new();
    seen.insert(current.clone());

    loop {
        let metadata = match fs::symlink_metadata(&current) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(ResolveError::NotFound(current));
            }
            Err(error) => {
                return Err(ResolveError::Io { path: current, source: error });
            }
        };

        if !metadata.file_type().is_symlink() {
            return Ok(Resolution { input, target: current, hops: chain.len(), chain });
        }

        if chain.len() >= max_hops {
            return Err(ResolveError::TooDeep { limit: max_hops, path: current });
        }

        chain.push(current.clone());
        let link = match fs::read_link(&current) {
            Ok(link) => link,
            Err(error) => return Err(ResolveError::Io { path: current, source: error }),
        };
        let next = normalize(&join_link(&current, &link));

        if seen.contains(&next) {
            chain.push(next.clone());
            return Err(ResolveError::Cycle { chain, repeat: next });
        }

        seen.insert(next.clone());
        current = next;
    }
}

fn join_link(current: &Path, link: &Path) -> PathBuf {
    if link.is_absolute() {
        return link.to_path_buf();
    }
    match current.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(link),
        _ => link.to_path_buf(),
    }
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            Component::RootDir => out.push(Component::RootDir.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                if out.file_name().is_some() {
                    out.pop();
                } else if !out.has_root() {
                    out.push("..");
                }
            }
            Component::Normal(part) => out.push(part),
        }
    }
    if out.as_os_str().is_empty() { PathBuf::from(".") } else { out }
}

#[cfg(test)]
mod tests {
    use super::{normalize, resolve_chain, ResolveError};
    use std::fs;
    use std::path::{Path, PathBuf};

    #[test]
    fn normalizes_dot_segments() {
        assert_eq!(normalize(Path::new("a/./b/../c")), PathBuf::from("a/c"));
        assert_eq!(normalize(Path::new("../a")), PathBuf::from("../a"));
    }

    #[cfg(unix)]
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("schain-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[cfg(unix)]
    #[test]
    fn follows_relative_chain() {
        use std::os::unix::fs::symlink;
        let dir = scratch("relative");
        let real = dir.join("real.txt");
        fs::write(&real, b"payload").unwrap();
        let b = dir.join("b");
        let a = dir.join("a");
        symlink("real.txt", &b).unwrap();
        symlink("b", &a).unwrap();
        let resolution = resolve_chain(&a, 8).unwrap();
        assert_eq!(resolution.target, real);
        assert_eq!(resolution.hops, 2);
    }

    #[cfg(unix)]
    #[test]
    fn reports_cycle() {
        use std::os::unix::fs::symlink;
        let dir = scratch("cycle");
        let a = dir.join("a");
        let b = dir.join("b");
        symlink("b", &a).unwrap();
        symlink("a", &b).unwrap();
        let error = resolve_chain(&a, 8).unwrap_err();
        assert!(matches!(error, ResolveError::Cycle { .. }));
    }

    #[cfg(unix)]
    #[test]
    fn stops_at_hop_limit() {
        use std::os::unix::fs::symlink;
        let dir = scratch("limit");
        let real = dir.join("real");
        let c = dir.join("c");
        let b = dir.join("b");
        let a = dir.join("a");
        fs::write(&real, b"x").unwrap();
        symlink("real", &c).unwrap();
        symlink("c", &b).unwrap();
        symlink("b", &a).unwrap();
        let error = resolve_chain(&a, 2).unwrap_err();
        assert!(matches!(error, ResolveError::TooDeep { limit: 2, .. }));
    }
}

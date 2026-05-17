use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use globset::{Glob, GlobBuilder, GlobMatcher, GlobSet, GlobSetBuilder};
use walkdir::WalkDir;

#[derive(Debug)]
pub struct CopyOptions {
    pub sources: Vec<String>,
    pub destination: PathBuf,
    pub up: usize,
    pub flat: bool,
    pub excludes: Vec<String>,
    pub all: bool,
    pub soft: bool,
    pub error_if_no_match: bool,
    pub follow: bool,
    pub verbose: bool,
}

#[derive(Debug, Eq, PartialEq)]
pub struct CopyReport {
    pub copied: usize,
}

#[derive(Debug)]
struct CopyPlan<'a> {
    source: &'a Path,
    destination: PathBuf,
}

pub fn copy_files(options: &CopyOptions) -> Result<CopyReport> {
    validate_options(options)?;
    validate_destination(&options.destination)?;
    let current_dir =
        std::env::current_dir().context("read current working directory for path mapping")?;

    let exclude_set = compile_excludes(&options.excludes)?;
    let matches = collect_matches(options, exclude_set.as_ref(), &current_dir)?;
    if matches.is_empty() {
        if options.error_if_no_match {
            bail!("no files matched the provided source patterns");
        }
        return Ok(CopyReport { copied: 0 });
    }

    let plan = build_copy_plan(options, &matches, &current_dir)?;
    if options.flat {
        validate_flat_collisions(&plan)?;
    }

    std::fs::create_dir_all(&options.destination).with_context(|| {
        format!(
            "create destination directory `{}`",
            options.destination.display()
        )
    })?;

    for copy in &plan {
        copy_one(copy, options)?;
    }

    Ok(CopyReport { copied: plan.len() })
}

fn validate_options(options: &CopyOptions) -> Result<()> {
    if options.sources.is_empty() {
        bail!("expected at least one source pattern and one destination directory");
    }

    for pattern in &options.sources {
        if pattern.is_empty() {
            bail!("source pattern cannot be empty");
        }
    }

    for pattern in &options.excludes {
        if pattern.is_empty() {
            bail!("exclude pattern cannot be empty");
        }
    }

    if options.destination.as_os_str().is_empty() {
        bail!("destination directory cannot be empty");
    }

    Ok(())
}

fn validate_destination(destination: &Path) -> Result<()> {
    if !destination
        .try_exists()
        .with_context(|| format!("check destination `{}`", destination.display()))?
    {
        return Ok(());
    }

    let metadata = std::fs::metadata(destination)
        .with_context(|| format!("read destination metadata `{}`", destination.display()))?;
    if !metadata.is_dir() {
        bail!(
            "destination `{}` exists but is not a directory",
            destination.display()
        );
    }

    Ok(())
}

fn collect_matches(
    options: &CopyOptions,
    exclude_set: Option<&GlobSet>,
    current_dir: &Path,
) -> Result<Vec<PathBuf>> {
    let mut matches = BTreeSet::new();

    for pattern in &options.sources {
        let matcher = compile_glob(pattern, "source")?.compile_matcher();
        let root = search_root(pattern);

        if !root
            .try_exists()
            .with_context(|| format!("check source root `{}`", root.display()))?
        {
            continue;
        }

        collect_pattern_matches(
            pattern,
            &root,
            &matcher,
            exclude_set,
            current_dir,
            options,
            &mut matches,
        )?;
    }

    Ok(matches.into_iter().collect())
}

fn collect_pattern_matches(
    pattern: &str,
    root: &Path,
    matcher: &GlobMatcher,
    exclude_set: Option<&GlobSet>,
    current_dir: &Path,
    options: &CopyOptions,
    matches: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    let pattern_allows_hidden = pattern_allows_hidden(pattern);

    for entry in WalkDir::new(root).follow_links(options.follow) {
        let entry = entry.with_context(|| format!("walk source root `{}`", root.display()))?;
        if !entry.file_type().is_file() {
            continue;
        }

        let path = entry.path();
        if !options.all && !pattern_allows_hidden && has_hidden_component(path, current_dir) {
            continue;
        }

        if matcher.is_match(path) && !is_excluded(path, exclude_set, current_dir)? {
            matches.insert(path.to_path_buf());
        }
    }

    Ok(())
}

fn build_copy_plan<'a>(
    options: &CopyOptions,
    sources: &'a [PathBuf],
    current_dir: &Path,
) -> Result<Vec<CopyPlan<'a>>> {
    let mut plan = Vec::with_capacity(sources.len());

    for source in sources {
        let relative_destination =
            destination_relative_path(source, options.up, options.flat, current_dir)?;
        plan.push(CopyPlan {
            source: source.as_path(),
            destination: options.destination.join(relative_destination),
        });
    }

    Ok(plan)
}

fn validate_flat_collisions(plan: &[CopyPlan<'_>]) -> Result<()> {
    let mut seen: BTreeMap<&Path, &Path> = BTreeMap::new();

    for copy in plan {
        if let Some(existing_source) = seen.insert(copy.destination.as_path(), copy.source) {
            bail!(
                "flat mode destination collision: `{}` and `{}` both map to `{}`",
                existing_source.display(),
                copy.source.display(),
                copy.destination.display()
            );
        }
    }

    Ok(())
}

fn copy_one(copy: &CopyPlan<'_>, options: &CopyOptions) -> Result<()> {
    if let Some(parent) = copy.destination.parent() {
        std::fs::create_dir_all(parent).with_context(|| {
            format!(
                "create parent directory `{}` for `{}`",
                parent.display(),
                copy.destination.display()
            )
        })?;
    }

    if options.soft
        && copy
            .destination
            .try_exists()
            .with_context(|| format!("check destination `{}`", copy.destination.display()))?
    {
        if options.verbose {
            eprintln!("skip existing: {}", copy.destination.display());
        }
        return Ok(());
    }

    if options.verbose {
        eprintln!(
            "copy from `{}` to `{}`",
            copy.source.display(),
            copy.destination.display()
        );
    }

    std::fs::copy(copy.source, &copy.destination).with_context(|| {
        format!(
            "copy `{}` to `{}`",
            copy.source.display(),
            copy.destination.display()
        )
    })?;

    Ok(())
}

fn compile_excludes(patterns: &[String]) -> Result<Option<GlobSet>> {
    if patterns.is_empty() {
        return Ok(None);
    }

    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        builder.add(compile_glob(pattern, "exclude")?);
    }

    let set = builder.build().context("build exclude pattern set")?;
    Ok(Some(set))
}

fn compile_glob(pattern: &str, kind: &str) -> Result<Glob> {
    GlobBuilder::new(pattern)
        .literal_separator(true)
        .build()
        .with_context(|| format!("invalid {kind} pattern `{pattern}`"))
}

fn is_excluded(path: &Path, exclude_set: Option<&GlobSet>, current_dir: &Path) -> Result<bool> {
    let Some(exclude_set) = exclude_set else {
        return Ok(false);
    };

    if exclude_set.is_match(path) {
        return Ok(true);
    }

    if let Ok(relative_path) = source_relative_path(path, current_dir) {
        return Ok(exclude_set.is_match(relative_path));
    }

    Ok(false)
}

fn destination_relative_path(
    source: &Path,
    up: usize,
    flat: bool,
    current_dir: &Path,
) -> Result<PathBuf> {
    if flat {
        return source
            .file_name()
            .map(PathBuf::from)
            .ok_or_else(|| anyhow!("source path `{}` has no file name", source.display()));
    }

    let relative_source = source_relative_path(source, current_dir)?;
    let mut destination = PathBuf::new();

    for component in relative_source.components().skip(up) {
        if let Component::Normal(part) = component {
            destination.push(part);
        }
    }

    if destination.as_os_str().is_empty() {
        bail!(
            "--up {up} strips all destination path components from `{}`",
            source.display()
        );
    }

    Ok(destination)
}

fn source_relative_path(path: &Path, current_dir: &Path) -> Result<PathBuf> {
    if path.is_absolute() {
        if let Ok(stripped) = path.strip_prefix(current_dir) {
            return safe_relative_path(stripped);
        }
    }

    safe_relative_path(path)
}

fn safe_relative_path(path: &Path) -> Result<PathBuf> {
    let mut relative_path = PathBuf::new();

    for component in path.components() {
        match component {
            Component::Normal(part) => relative_path.push(part),
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
            Component::ParentDir => {
                bail!(
                    "source path `{}` cannot be copied safely because it contains `..`",
                    path.display()
                );
            }
        }
    }

    if relative_path.as_os_str().is_empty() {
        bail!(
            "source path `{}` has no relative destination components",
            path.display()
        );
    }

    Ok(relative_path)
}

fn search_root(pattern: &str) -> PathBuf {
    let path = Path::new(pattern);
    let mut root = PathBuf::new();

    for component in path.components() {
        match component {
            Component::Prefix(prefix) => root.push(prefix.as_os_str()),
            Component::RootDir => root.push(component.as_os_str()),
            Component::CurDir => root.push(component.as_os_str()),
            Component::ParentDir => root.push(component.as_os_str()),
            Component::Normal(part) => {
                if part.to_str().is_some_and(contains_glob_meta) {
                    break;
                }
                root.push(part);
            }
        }
    }

    if root.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        root
    }
}

fn contains_glob_meta(component: &str) -> bool {
    component
        .bytes()
        .any(|byte| matches!(byte, b'*' | b'?' | b'[' | b']' | b'{' | b'}'))
}

fn pattern_allows_hidden(pattern: &str) -> bool {
    Path::new(pattern)
        .components()
        .any(|component| match component {
            Component::Normal(part) => part.as_encoded_bytes().starts_with(b"."),
            Component::CurDir
            | Component::ParentDir
            | Component::RootDir
            | Component::Prefix(_) => false,
        })
}

fn has_hidden_component(path: &Path, current_dir: &Path) -> bool {
    let relative_path = path.strip_prefix(current_dir).unwrap_or(path);
    relative_path.components().any(|component| match component {
        Component::Normal(part) => part.as_encoded_bytes().starts_with(b"."),
        Component::CurDir | Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
            false
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{destination_relative_path, search_root};
    use std::path::{Path, PathBuf};

    const CURRENT_DIR: &str = "/workspace/project";

    #[test]
    fn destination_relative_path_preserves_relative_path_by_default() {
        let mapped = destination_relative_path(
            Path::new("src/styles/app.css"),
            0,
            false,
            Path::new(CURRENT_DIR),
        )
        .expect("relative destination should map");

        assert_eq!(mapped, PathBuf::from("src/styles/app.css"));
    }

    #[test]
    fn destination_relative_path_strips_leading_components() {
        let mapped = destination_relative_path(
            Path::new("src/styles/app.css"),
            1,
            false,
            Path::new(CURRENT_DIR),
        )
        .expect("relative destination should map");

        assert_eq!(mapped, PathBuf::from("styles/app.css"));
    }

    #[test]
    fn destination_relative_path_flattens_to_basename() {
        let mapped = destination_relative_path(
            Path::new("src/styles/app.css"),
            0,
            true,
            Path::new(CURRENT_DIR),
        )
        .expect("flat destination should map");

        assert_eq!(mapped, PathBuf::from("app.css"));
    }

    #[test]
    fn destination_relative_path_rejects_parent_components() {
        let error = destination_relative_path(
            Path::new("../src/app.css"),
            0,
            false,
            Path::new(CURRENT_DIR),
        )
        .expect_err("parent components must not escape destination");

        assert!(error.to_string().contains("contains `..`"));
    }

    #[test]
    fn destination_relative_path_strips_current_directory_from_absolute_source() {
        let mapped = destination_relative_path(
            Path::new("/workspace/project/src/styles/app.css"),
            0,
            false,
            Path::new(CURRENT_DIR),
        )
        .expect("absolute source under current directory should map");

        assert_eq!(mapped, PathBuf::from("src/styles/app.css"));
    }

    #[test]
    fn search_root_uses_literal_prefix_before_glob() {
        assert_eq!(search_root("src/**/*.css"), PathBuf::from("src"));
        assert_eq!(search_root("*.css"), PathBuf::from("."));
        assert_eq!(search_root("src/app.css"), PathBuf::from("src/app.css"));
    }
}

//! `check-unsafe`: keeps the `unsafe` policy of ADR 0006 in the source of every workspace member
//! (spec 019 §4.4), by reading the repository's own files and running no code from them.
//!
//! It reports, sorted by path and line:
//!
//! 1. a member whose manifest lacks `[lints] workspace = true`;
//! 2. a member that is not in [`APPROVED`], or whose root file lacks the attributes its entry
//!    gives (`forbid` or the three `deny`), because one is missing, at another level or inside a
//!    `cfg_attr`;
//! 3. an attribute whose tokens contain the identifier `unsafe_code`, other than the root
//!    attributes of 2, a `forbid(unsafe_code)` (it only tightens, so it is allowed anywhere) and
//!    `#[allow(unsafe_code)]` as the only lint of an outer attribute on a `mod` that [`APPROVED`]
//!    names for that crate and that has no `#[path]`;
//! 4. an approved module that no `mod` declares (a stale entry).
//!
//! Files are parsed with `syn`, so `unsafe_code` in a string, a comment or this file's own list
//! is not a finding. The attributes of an item produced by a macro are not visible to it.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use proc_macro2::{TokenStream, TokenTree};
use syn::visit::Visit;

/// What a crate's root file must say about `unsafe`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Level {
    /// `#![forbid(unsafe_code)]`: no `unsafe` anywhere in the crate.
    Forbid,
    /// The three `deny` attributes of ADR 0006 decision 2: `unsafe` only in approved modules.
    Deny,
}

/// One approved crate: its name, its level and the modules (by path from the crate root) that
/// may carry `#[allow(unsafe_code)]`. A change here is a diff to `xtask` and shows in review.
struct Approved {
    /// The package name.
    krate: &'static str,
    /// What the crate root must hold.
    level: Level,
    /// The modules allowed `#[allow(unsafe_code)]`.
    modules: &'static [&'static str],
}

/// The approved crates (spec 019 §4.4).
const APPROVED: &[Approved] = &[
    Approved {
        krate: "xtask",
        level: Level::Forbid,
        modules: &[],
    },
    Approved {
        krate: "abi",
        level: Level::Forbid,
        modules: &[],
    },
    Approved {
        krate: "kernel",
        level: Level::Forbid,
        modules: &[],
    },
    Approved {
        krate: "hw",
        level: Level::Deny,
        modules: &["x86_64", "aarch64", "riscv64"],
    },
    Approved {
        krate: "kernel-image",
        level: Level::Deny,
        modules: &["entry"],
    },
];

/// The inner attributes a `Deny` crate's root must carry, as `(lint level, lint)`.
const DENY_ATTRIBUTES: &[(&str, &str)] = &[
    ("deny", "unsafe_code"),
    ("deny", "unsafe_op_in_unsafe_fn"),
    ("deny", "clippy::missing_safety_doc"),
];

/// One finding: the file, the 1-based line when there is one, and what is wrong.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Problem {
    path: String,
    line: Option<usize>,
    message: String,
}

impl Problem {
    fn new(path: &str, line: Option<usize>, message: impl Into<String>) -> Self {
        Self {
            path: path.to_string(),
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for Problem {
    /// `<path>:<line>: <message>`, or `<path>: <message>` without a line.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}:{line}: {}", self.path, self.message),
            None => write!(f, "{}: {}", self.path, self.message),
        }
    }
}

/// A workspace member: its package name and its directory relative to the repository root, with
/// `/` separators.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Member {
    name: String,
    dir: String,
}

/// What the check reads: the members, and the member manifests and `.rs` files as
/// `(path from the repository root with / separators, contents)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tree {
    members: Vec<Member>,
    files: Vec<(String, String)>,
}

/// Runs every check on `tree`. Returns the problems sorted by path, line and message.
pub(crate) fn check(tree: &Tree) -> Vec<Problem> {
    let mut problems = Vec::new();
    for member in &tree.members {
        check_member(tree, member, &mut problems);
    }
    problems.sort();
    problems
}

fn file<'a>(tree: &'a Tree, path: &str) -> Option<&'a str> {
    tree.files
        .iter()
        .find(|(p, _)| p == path)
        .map(|(_, text)| text.as_str())
}

fn check_member(tree: &Tree, member: &Member, problems: &mut Vec<Problem>) {
    let manifest_path = format!("{}/Cargo.toml", member.dir);
    let approved = APPROVED.iter().find(|a| a.krate == member.name);

    let inherits = file(tree, &manifest_path)
        .and_then(|text| text.parse::<toml::Table>().ok())
        .and_then(|t| t.get("lints")?.get("workspace")?.as_bool())
        == Some(true);
    if !inherits {
        problems.push(Problem::new(
            &manifest_path,
            None,
            format!("member `{}` lacks `[lints] workspace = true`", member.name),
        ));
    }
    if approved.is_none() {
        problems.push(Problem::new(
            &manifest_path,
            None,
            format!(
                "member `{}` is not in the approved list of `xtask/src/check_unsafe.rs`",
                member.name
            ),
        ));
    }

    let modules: &[&str] = approved.map_or(&[], |a| a.modules);
    let src = format!("{}/src/", member.dir);
    let prefix = format!("{}/", member.dir);
    let root_path = ["lib.rs", "main.rs"]
        .map(|name| format!("{src}{name}"))
        .into_iter()
        .find(|p| file(tree, p).is_some());
    let mut declared = BTreeSet::new();
    let mut files: Vec<&(String, String)> = tree
        .files
        .iter()
        .filter(|(p, _)| p.starts_with(&prefix) && is_rust(p))
        .collect();
    files.sort();
    for (path, text) in files {
        let syntax = match syn::parse_file(text) {
            Ok(syntax) => syntax,
            Err(e) => {
                problems.push(Problem::new(
                    path,
                    Some(e.span().start().line),
                    format!("cannot parse: {e}"),
                ));
                continue;
            }
        };
        let mut scan = Scan {
            path,
            approved: modules,
            module: module_of(path, &src),
            nested: Vec::new(),
            in_block: 0,
            declared: &mut declared,
            problems,
        };
        let is_root = root_path.as_deref() == Some(path.as_str());
        for attr in &syntax.attrs {
            let required = is_root
                && approved.is_some_and(|a| a.level == Level::Deny)
                && is_lint_attr(attr, "deny", "unsafe_code");
            if !required {
                scan.attribute(attr);
            }
        }
        for item in &syntax.items {
            scan.visit_item(item);
        }
    }

    if let Some(approved) = approved {
        check_root(
            tree,
            member,
            approved,
            root_path.as_deref(),
            &declared,
            problems,
        );
    }
}

/// Findings 2 (the root attributes) and 4 (stale approved modules) for an approved member.
fn check_root(
    tree: &Tree,
    member: &Member,
    approved: &Approved,
    root_path: Option<&str>,
    declared: &BTreeSet<String>,
    problems: &mut Vec<Problem>,
) {
    match (root_path, file_syntax(tree, root_path)) {
        (Some(root), Some(syntax)) => {
            for (level, lint) in required_attributes(approved.level) {
                if !syntax.attrs.iter().any(|a| is_lint_attr(a, level, lint)) {
                    problems.push(Problem::new(
                        root,
                        None,
                        format!("crate root lacks `#![{level}({lint})]`"),
                    ));
                }
            }
        }
        (Some(_), None) => {} // already reported as a parse error
        (None, _) => problems.push(Problem::new(
            &format!("{}/src", member.dir),
            None,
            "no `lib.rs` or `main.rs`",
        )),
    }
    let root = root_path.unwrap_or_default();
    for module in approved.modules {
        if !declared.contains(*module) {
            problems.push(Problem::new(
                root,
                None,
                format!(
                    "approved module `{module}` of `{}` is not declared (stale entry)",
                    member.name
                ),
            ));
        }
    }
}

fn is_rust(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|e| e == "rs")
}

fn file_syntax(tree: &Tree, path: Option<&str>) -> Option<syn::File> {
    syn::parse_file(file(tree, path?)?).ok()
}

/// The inner attributes a crate root must carry at `level`.
fn required_attributes(level: Level) -> Vec<(&'static str, &'static str)> {
    match level {
        Level::Forbid => vec![("forbid", "unsafe_code")],
        Level::Deny => DENY_ATTRIBUTES.to_vec(),
    }
}

/// The module path of the file `path` as `Some(components)`: `src/lib.rs` and `src/main.rs`
/// are the root, `src/a/b.rs` and `src/a/b/mod.rs` are `a::b`. A file outside `src/`, or under
/// `src/bin/`, is not part of the crate's module tree: `None`.
fn module_of(path: &str, src: &str) -> Option<Vec<String>> {
    let rest = path.strip_prefix(src)?.strip_suffix(".rs")?;
    let mut parts: Vec<String> = rest.split('/').map(str::to_string).collect();
    if parts == ["lib"] || parts == ["main"] {
        return Some(Vec::new());
    }
    if parts.first().is_some_and(|p| p == "bin") {
        return None;
    }
    if parts.last().is_some_and(|p| p == "mod") {
        parts.pop();
    }
    Some(parts)
}

/// Whether `attr` is the inner attribute `#![level(lint)]` with exactly that lint.
fn is_lint_attr(attr: &syn::Attribute, level: &str, lint: &str) -> bool {
    matches!(attr.style, syn::AttrStyle::Inner(_))
        && lint_list(attr, level).is_some_and(|l| l == lint)
}

/// The tokens of `attr` as text without spaces when it is a list attribute named `name`.
fn lint_list(attr: &syn::Attribute, name: &str) -> Option<String> {
    match &attr.meta {
        syn::Meta::List(list) if list.path.is_ident(name) => Some(
            list.tokens
                .to_string()
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect(),
        ),
        _ => None,
    }
}

/// Whether any identifier in `tokens`, at any depth, is `unsafe_code`.
fn tokens_name_unsafe_code(tokens: &TokenStream) -> bool {
    tokens.clone().into_iter().any(|tree| match tree {
        TokenTree::Ident(ident) => is_unsafe_code(&ident),
        TokenTree::Group(group) => tokens_name_unsafe_code(&group.stream()),
        TokenTree::Punct(_) | TokenTree::Literal(_) => false,
    })
}

fn is_unsafe_code(ident: &proc_macro2::Ident) -> bool {
    let text = ident.to_string();
    text.strip_prefix("r#").unwrap_or(&text) == "unsafe_code"
}

/// Whether the attribute's path or tokens contain the identifier `unsafe_code`.
fn names_unsafe_code(attr: &syn::Attribute) -> bool {
    let in_path = |path: &syn::Path| path.segments.iter().any(|s| is_unsafe_code(&s.ident));
    match &attr.meta {
        syn::Meta::Path(path) => in_path(path),
        syn::Meta::List(list) => in_path(&list.path) || tokens_name_unsafe_code(&list.tokens),
        syn::Meta::NameValue(nv) => in_path(&nv.path),
    }
}

/// Walks one file's items and attributes.
struct Scan<'a> {
    path: &'a str,
    /// The modules the crate's list approves.
    approved: &'a [&'a str],
    /// The module path of the file; `None` outside the crate's module tree.
    module: Option<Vec<String>>,
    /// The inline modules entered so far.
    nested: Vec<String>,
    /// How many blocks (function bodies) deep the walk is; a `mod` there is not a module of the
    /// crate root's tree.
    in_block: usize,
    declared: &'a mut BTreeSet<String>,
    problems: &'a mut Vec<Problem>,
}

impl Scan<'_> {
    fn report(&mut self, attr: &syn::Attribute, message: &str) {
        let line = attr.pound_token.span.start().line;
        self.problems
            .push(Problem::new(self.path, Some(line), message));
    }

    /// An attribute no rule excuses: a finding when it names `unsafe_code`, unless it is a
    /// `forbid`.
    fn attribute(&mut self, attr: &syn::Attribute) {
        if names_unsafe_code(attr) && lint_list(attr, "forbid").is_none() {
            self.report(
                attr,
                "attribute names `unsafe_code`: only `forbid(unsafe_code)` and a sole \
                 `#[allow(unsafe_code)]` on an approved module are allowed",
            );
        }
    }

    /// The `::`-joined module path of a `mod` called `name` here, when it is in the crate's
    /// module tree.
    fn module_path(&self, name: &str) -> Option<String> {
        if self.in_block > 0 {
            return None;
        }
        let mut parts = self.module.clone()?;
        parts.extend(self.nested.iter().cloned());
        parts.push(name.to_string());
        Some(parts.join("::"))
    }
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_attribute(&mut self, attr: &'ast syn::Attribute) {
        self.attribute(attr);
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        self.in_block += 1;
        syn::visit::visit_block(self, block);
        self.in_block -= 1;
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        let name = item.ident.to_string();
        let path = self.module_path(&name);
        let approved = path.as_deref().is_some_and(|p| self.approved.contains(&p));
        if let Some(path) = &path {
            self.declared.insert(path.clone());
        }
        let has_path = item.attrs.iter().any(|a| a.path().is_ident("path"));
        for attr in &item.attrs {
            let sole_allow = matches!(attr.style, syn::AttrStyle::Outer)
                && lint_list(attr, "allow")
                    .is_some_and(|l| l == "unsafe_code" || l == "unsafe_code,");
            if approved && sole_allow {
                if has_path {
                    self.report(
                        attr,
                        "`#[allow(unsafe_code)]` on an approved module that also carries `#[path]`",
                    );
                }
            } else {
                self.attribute(attr);
            }
        }
        if let Some((_, items)) = &item.content {
            self.nested.push(name);
            for inner in items {
                self.visit_item(inner);
            }
            self.nested.pop();
        }
    }
}

/// The `check-unsafe` command: prints each problem, then a summary; fails when there is any.
pub(crate) fn run() -> Result<(), String> {
    let cwd =
        std::env::current_dir().map_err(|e| format!("cannot read the current directory: {e}"))?;
    let problems = check(&load(&cwd)?);
    for problem in &problems {
        println!("{problem}");
    }
    match problems.len() {
        0 => {
            println!("check-unsafe: 0 problems");
            Ok(())
        }
        1 => Err("check-unsafe: 1 problem".to_string()),
        n => Err(format!("check-unsafe: {n} problems")),
    }
}

/// Reads the workspace that contains `dir` (any directory inside it): members from
/// `cargo metadata --no-deps`, then each member's manifest and every `.rs` file under its
/// directory. The result does not depend on which directory inside the workspace is given.
pub(crate) fn load(dir: &Path) -> Result<Tree, String> {
    let out = Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(dir)
        .output()
        .map_err(|e| format!("failed to run cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let meta: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata output: {e}"))?;
    let root = PathBuf::from(
        meta["workspace_root"]
            .as_str()
            .ok_or("cargo metadata: no workspace_root")?,
    );
    let members_ids: BTreeSet<&str> = meta["workspace_members"]
        .as_array()
        .ok_or("cargo metadata: no workspace_members")?
        .iter()
        .filter_map(serde_json::Value::as_str)
        .collect();
    let mut members = Vec::new();
    let mut files = Vec::new();
    for package in meta["packages"]
        .as_array()
        .ok_or("cargo metadata: no packages")?
    {
        if !package["id"]
            .as_str()
            .is_some_and(|id| members_ids.contains(id))
        {
            continue;
        }
        let name = package["name"].as_str().ok_or("cargo metadata: no name")?;
        let manifest = Path::new(
            package["manifest_path"]
                .as_str()
                .ok_or("no manifest_path")?,
        );
        let member_dir = manifest.parent().ok_or("manifest without a directory")?;
        let relative = member_dir
            .strip_prefix(&root)
            .map_err(|_| format!("member `{name}` is outside the workspace"))?;
        let dir_text = relative_text(relative);
        files.push((format!("{dir_text}/Cargo.toml"), read(manifest)?));
        collect_rs(member_dir, &dir_text, &mut files)?;
        members.push(Member {
            name: name.to_string(),
            dir: dir_text,
        });
    }
    members.sort_by(|a, b| a.name.cmp(&b.name));
    files.sort();
    files.dedup();
    Ok(Tree { members, files })
}

fn relative_text(path: &Path) -> String {
    path.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

/// Adds every `.rs` file under `dir` (symlinks are not followed, `target` is skipped) to
/// `files` as `<prefix>/<path below dir>`.
fn collect_rs(dir: &Path, prefix: &str, files: &mut Vec<(String, String)>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_dir() {
            if name != "target" {
                collect_rs(&entry.path(), &format!("{prefix}/{name}"), files)?;
            }
        } else if kind.is_file() && is_rust(&name) {
            files.push((format!("{prefix}/{name}"), read(&entry.path())?));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The five members of this workspace, as the loader reports them.
    fn members() -> Vec<Member> {
        [
            ("xtask", "xtask"),
            ("abi", "crates/abi"),
            ("kernel", "crates/kernel"),
            ("hw", "crates/hw"),
            ("kernel-image", "crates/kernel-image"),
        ]
        .map(|(name, dir)| Member {
            name: name.to_string(),
            dir: dir.to_string(),
        })
        .to_vec()
    }

    const MANIFEST: &str = "[package]\nname = \"x\"\n\n[lints]\nworkspace = true\n";

    const HW_ROOT: &str = "#![no_std]\n#![deny(unsafe_code)]\n#![deny(unsafe_op_in_unsafe_fn)]\n\
         #![deny(clippy::missing_safety_doc)]\n\n\
         #[allow(unsafe_code)]\npub mod x86_64;\n\n\
         #[allow(unsafe_code)]\npub mod aarch64 {\n    //! inline\n}\n\n\
         #[allow(unsafe_code)]\npub mod riscv64;\n\npub mod host;\n";

    /// A tree that passes: every member inherits the lints, has its root attributes and its
    /// approved modules, and mentions `unsafe_code` in a string, a comment and a raw string.
    fn good_files() -> Vec<(String, String)> {
        let mut files = vec![];
        for m in members() {
            files.push((format!("{}/Cargo.toml", m.dir), MANIFEST.to_string()));
        }
        let mut add = |path: &str, text: &str| files.push((path.to_string(), text.to_string()));
        add(
            "xtask/src/main.rs",
            "#![forbid(unsafe_code)]\n// unsafe_code in a comment\n\
             const A: &str = \"#[allow(unsafe_code)]\";\n\
             const B: &str = r#\"#![allow(unsafe_code)]\"#;\n",
        );
        add("crates/abi/src/lib.rs", "#![forbid(unsafe_code)]\n");
        add("crates/kernel/src/lib.rs", "#![forbid(unsafe_code)]\n");
        add("crates/hw/src/lib.rs", HW_ROOT);
        add("crates/hw/src/x86_64.rs", "//! x86_64\n");
        add("crates/hw/src/riscv64.rs", "//! riscv64\n");
        add("crates/hw/src/host.rs", "#![forbid(unsafe_code)]\n");
        add(
            "crates/kernel-image/src/main.rs",
            "#![no_std]\n#![deny(unsafe_code)]\n#![deny(unsafe_op_in_unsafe_fn)]\n\
             #![deny(clippy::missing_safety_doc)]\n\n\
             #[allow(unsafe_code)]\nmod entry;\n#[forbid(unsafe_code)]\nmod panic;\n",
        );
        add("crates/kernel-image/src/entry.rs", "//! entry\n");
        add("crates/kernel-image/src/panic.rs", "//! panic\n");
        files
    }

    fn tree_of(files: Vec<(String, String)>) -> Tree {
        Tree {
            members: members(),
            files,
        }
    }

    /// `good_files` with `path` set to `text` (added when absent).
    fn with(path: &str, text: &str) -> Tree {
        let mut files = good_files();
        match files.iter_mut().find(|(p, _)| p == path) {
            Some(file) => file.1 = text.to_string(),
            None => files.push((path.to_string(), text.to_string())),
        }
        tree_of(files)
    }

    fn lines(tree: &Tree) -> Vec<String> {
        check(tree).iter().map(ToString::to_string).collect()
    }

    fn only(expected: &[&str]) -> Vec<String> {
        expected.iter().map(ToString::to_string).collect()
    }

    const NOT_ALLOWED: &str = "attribute names `unsafe_code`: only `forbid(unsafe_code)` and a sole \
         `#[allow(unsafe_code)]` on an approved module are allowed";

    fn not_allowed(path: &str, line: usize) -> String {
        format!("{path}:{line}: {NOT_ALLOWED}")
    }

    #[test]
    fn check_unsafe_passes_the_good_tree() {
        // Controls: a string, a comment and a raw string naming `unsafe_code`, `forbid` on a
        // module, the approved `allow` as `mod x;` and as an inline module.
        assert_eq!(lines(&tree_of(good_files())), Vec::<String>::new());
    }

    #[test]
    fn check_unsafe_passes_the_good_tree_with_crlf() {
        // Mutation: a line-based or `\n`-only reader finds nothing or something else in CRLF.
        let files = good_files()
            .into_iter()
            .map(|(p, t)| (p, t.replace('\n', "\r\n")))
            .collect();
        assert_eq!(lines(&tree_of(files)), Vec::<String>::new());
    }

    #[test]
    fn check_unsafe_reports_a_manifest_without_inherited_lints() {
        // Finding 1. Mutation: not reading `[lints] workspace`, or accepting `[lints]` alone.
        let expected =
            only(&["crates/abi/Cargo.toml: member `abi` lacks `[lints] workspace = true`"]);
        let t = with("crates/abi/Cargo.toml", "[package]\nname = \"abi\"\n");
        assert_eq!(lines(&t), expected);
        let t = with(
            "crates/abi/Cargo.toml",
            "[package]\nname = \"abi\"\n[lints]\n",
        );
        assert_eq!(lines(&t), expected);
        let t = with(
            "crates/abi/Cargo.toml",
            "[package]\nname = \"abi\"\n[lints]\nworkspace = false\n",
        );
        assert_eq!(lines(&t), expected);
    }

    #[test]
    fn check_unsafe_reports_a_member_not_in_the_list() {
        // Finding 2. Mutation: skipping members that the list does not name.
        let mut t = tree_of(good_files());
        t.members.push(Member {
            name: "extra".to_string(),
            dir: "crates/extra".to_string(),
        });
        t.files
            .push(("crates/extra/Cargo.toml".to_string(), MANIFEST.to_string()));
        t.files
            .push(("crates/extra/src/lib.rs".to_string(), String::new()));
        assert_eq!(
            lines(&t),
            only(&[
                "crates/extra/Cargo.toml: member `extra` is not in the approved list of \
                    `xtask/src/check_unsafe.rs`"
            ])
        );
    }

    #[test]
    fn check_unsafe_reports_a_root_without_forbid() {
        // Finding 2, `forbid` crate. Mutation: not looking at the root file.
        let t = with("crates/abi/src/lib.rs", "#![no_std]\n");
        assert_eq!(
            lines(&t),
            only(&["crates/abi/src/lib.rs: crate root lacks `#![forbid(unsafe_code)]`"])
        );
    }

    #[test]
    fn check_unsafe_reports_deny_where_the_list_says_forbid() {
        // Mutation: treating `deny` as good enough for a `forbid` crate. The `deny` is also a
        // finding of 3 (only `forbid` is allowed anywhere), so both are listed.
        let t = with("crates/abi/src/lib.rs", "#![deny(unsafe_code)]\n");
        assert_eq!(
            lines(&t),
            only(&[
                "crates/abi/src/lib.rs: crate root lacks `#![forbid(unsafe_code)]`",
                &not_allowed("crates/abi/src/lib.rs", 1),
            ])
        );
    }

    #[test]
    fn check_unsafe_reports_a_root_forbid_inside_cfg_attr() {
        // Mutation: accepting a `cfg_attr` that wraps `forbid(unsafe_code)` as the root attribute.
        let t = with(
            "crates/kernel/src/lib.rs",
            "#![cfg_attr(all(), forbid(unsafe_code))]\n",
        );
        assert_eq!(
            lines(&t),
            only(&[
                "crates/kernel/src/lib.rs: crate root lacks `#![forbid(unsafe_code)]`",
                &not_allowed("crates/kernel/src/lib.rs", 1),
            ])
        );
    }

    #[test]
    fn check_unsafe_reports_each_missing_deny_attribute() {
        // Mutation: checking only `deny(unsafe_code)`, or only two of the three.
        let all = [
            "#![deny(unsafe_code)]\n",
            "#![deny(unsafe_op_in_unsafe_fn)]\n",
            "#![deny(clippy::missing_safety_doc)]\n",
        ];
        let names = [
            "#![deny(unsafe_code)]",
            "#![deny(unsafe_op_in_unsafe_fn)]",
            "#![deny(clippy::missing_safety_doc)]",
        ];
        for (skip, name) in names.iter().enumerate() {
            let kept: String = (0..3).filter(|&i| i != skip).map(|i| all[i]).collect();
            let root = format!(
                "{kept}#[allow(unsafe_code)]\npub mod x86_64;\n\
                #[allow(unsafe_code)]\npub mod aarch64;\n#[allow(unsafe_code)]\npub mod riscv64;\n"
            );
            let t = with("crates/hw/src/lib.rs", &root);
            assert_eq!(
                lines(&t),
                only(&[&format!("crates/hw/src/lib.rs: crate root lacks `{name}`")]),
                "without {name}"
            );
        }
    }

    #[test]
    fn check_unsafe_reports_a_deny_attribute_at_another_level() {
        // Mutation: matching the lint name and ignoring the level (`warn` is not `deny`).
        let root = HW_ROOT.replace(
            "#![deny(unsafe_op_in_unsafe_fn)]",
            "#![warn(unsafe_op_in_unsafe_fn)]",
        );
        let t = with("crates/hw/src/lib.rs", &root);
        assert_eq!(
            lines(&t),
            only(&["crates/hw/src/lib.rs: crate root lacks `#![deny(unsafe_op_in_unsafe_fn)]`"])
        );
    }

    #[test]
    fn check_unsafe_reports_an_allow_next_to_another_lint() {
        // Finding 3. Mutation: matching `allow(unsafe_code` only as a prefix, or `contains`.
        let root = HW_ROOT.replace(
            "#[allow(unsafe_code)]\npub mod aarch64 {",
            "#[allow(dead_code, unsafe_code)]\npub mod aarch64 {",
        );
        let t = with("crates/hw/src/lib.rs", &root);
        assert_eq!(lines(&t), only(&[&not_allowed("crates/hw/src/lib.rs", 9)]));
    }

    #[test]
    fn check_unsafe_reports_an_expect() {
        // Finding 3. Mutation: treating `expect` like `allow`.
        let root = HW_ROOT.replace(
            "#[allow(unsafe_code)]\npub mod riscv64;",
            "#[expect(unsafe_code)]\npub mod riscv64;",
        );
        let t = with("crates/hw/src/lib.rs", &root);
        assert_eq!(lines(&t), only(&[&not_allowed("crates/hw/src/lib.rs", 14)]));
    }

    #[test]
    fn check_unsafe_reports_an_allow_inside_cfg_attr() {
        // Finding 3. Mutation: looking only at attributes whose path is `allow`.
        let root = HW_ROOT.replace(
            "#[allow(unsafe_code)]\npub mod riscv64;",
            "#[cfg_attr(all(), allow(unsafe_code))]\npub mod riscv64;",
        );
        let t = with("crates/hw/src/lib.rs", &root);
        assert_eq!(lines(&t), only(&[&not_allowed("crates/hw/src/lib.rs", 14)]));
    }

    #[test]
    fn check_unsafe_reports_an_inner_allow() {
        // Finding 3. Mutation: accepting an inner `#![allow(unsafe_code)]` in an approved module's
        // file because the module is approved.
        let t = with("crates/hw/src/x86_64.rs", "#![allow(unsafe_code)]\n");
        assert_eq!(
            lines(&t),
            only(&[&not_allowed("crates/hw/src/x86_64.rs", 1)])
        );
        // And in an inline approved module.
        let root = HW_ROOT.replace("    //! inline\n", "    #![allow(unsafe_code)]\n");
        let t = with("crates/hw/src/lib.rs", &root);
        assert_eq!(lines(&t), only(&[&not_allowed("crates/hw/src/lib.rs", 11)]));
    }

    #[test]
    fn check_unsafe_reports_an_approved_module_with_path() {
        // Finding 3. Mutation: not looking at `#[path]` (which can point the module anywhere).
        let root = HW_ROOT.replace(
            "#[allow(unsafe_code)]\npub mod riscv64;",
            "#[allow(unsafe_code)]\n#[path = \"elsewhere.rs\"]\npub mod riscv64;",
        );
        let t = with("crates/hw/src/lib.rs", &root);
        assert_eq!(
            lines(&t),
            only(&[
                "crates/hw/src/lib.rs:14: `#[allow(unsafe_code)]` on an approved module that \
                    also carries `#[path]`"
            ])
        );
    }

    #[test]
    fn check_unsafe_reports_an_allow_on_a_module_the_list_does_not_name() {
        // Finding 3. Mutation: accepting an `allow` on any `mod`, or on any `hw` module.
        let root = format!("{HW_ROOT}#[allow(unsafe_code)]\npub mod extra;\n");
        let t = with("crates/hw/src/lib.rs", &root);
        assert_eq!(lines(&t), only(&[&not_allowed("crates/hw/src/lib.rs", 18)]));
        // The name is by path from the crate root: `x86_64` nested in another module is not it.
        let root = format!(
            "{HW_ROOT}pub mod outer {{\n    #[allow(unsafe_code)]\n    pub mod x86_64 {{}}\n}}\n"
        );
        let t = with("crates/hw/src/lib.rs", &root);
        assert_eq!(lines(&t), only(&[&not_allowed("crates/hw/src/lib.rs", 19)]));
        // Another crate's approved module is not approved here.
        let t = with(
            "crates/kernel-image/src/main.rs",
            &format!(
                "{}#[allow(unsafe_code)]\nmod x86_64;\n",
                "#![deny(unsafe_code)]\n#![deny(unsafe_op_in_unsafe_fn)]\n#![deny(clippy::missing_safety_doc)]\n#[allow(unsafe_code)]\nmod entry;\n"
            ),
        );
        assert_eq!(
            lines(&t),
            only(&[&not_allowed("crates/kernel-image/src/main.rs", 6)])
        );
    }

    #[test]
    fn check_unsafe_reports_an_allow_on_a_function_in_an_approved_file() {
        // Finding 3. Mutation: approving by file instead of by `mod` item.
        let t = with(
            "crates/hw/src/x86_64.rs",
            "#[allow(unsafe_code)]\npub fn f() {}\n",
        );
        assert_eq!(
            lines(&t),
            only(&[&not_allowed("crates/hw/src/x86_64.rs", 1)])
        );
        // A `mod` inside a function body is not at the crate root even when named `entry`.
        let t = with(
            "crates/kernel-image/src/entry.rs",
            "fn f() {\n    #[allow(unsafe_code)]\n    mod entry {}\n}\n",
        );
        assert_eq!(
            lines(&t),
            only(&[&not_allowed("crates/kernel-image/src/entry.rs", 2)])
        );
    }

    #[test]
    fn check_unsafe_reports_an_allow_in_tests() {
        // Finding 3. Mutation: scanning `src/` only.
        let t = with("crates/abi/tests/t.rs", "#[allow(unsafe_code)]\nmod m {}\n");
        assert_eq!(lines(&t), only(&[&not_allowed("crates/abi/tests/t.rs", 1)]));
        // `build.rs`, `examples/` and `benches/` too.
        for path in [
            "crates/abi/build.rs",
            "crates/abi/examples/e.rs",
            "crates/abi/benches/b.rs",
        ] {
            let t = with(path, "#![allow(unsafe_code)]\n");
            assert_eq!(lines(&t), only(&[&not_allowed(path, 1)]), "{path}");
        }
    }

    #[test]
    fn check_unsafe_reports_a_stale_approved_module() {
        // Finding 4. Mutation: not comparing the declared modules with the list. `riscv64` is no
        // longer declared; an out-of-line and an inline declaration both count as found (the
        // good tree has both, and passes).
        let root = HW_ROOT.replace("#[allow(unsafe_code)]\npub mod riscv64;\n", "");
        let t = with("crates/hw/src/lib.rs", &root);
        assert_eq!(
            lines(&t),
            only(&[
                "crates/hw/src/lib.rs: approved module `riscv64` of `hw` is not declared (stale entry)"
            ])
        );
    }

    #[test]
    fn check_unsafe_reports_a_file_that_does_not_parse() {
        // Mutation: skipping a file that fails to parse (it would hide an `allow`).
        let t = with("crates/abi/src/other.rs", "fn (\n");
        let found = lines(&t);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("crates/abi/src/other.rs:1: cannot parse: "),
            "{found:?}"
        );
    }

    #[test]
    fn check_unsafe_sorts_its_problems() {
        // Mutation: reporting in discovery order.
        let mut files = good_files();
        files.push((
            "crates/abi/tests/b.rs".to_string(),
            "#[allow(unsafe_code)]\nmod m {}\n".to_string(),
        ));
        files.push((
            "crates/abi/tests/a.rs".to_string(),
            "\n#[allow(unsafe_code)]\nmod m {}\n".to_string(),
        ));
        let found = lines(&tree_of(files));
        assert_eq!(
            found,
            only(&[
                &not_allowed("crates/abi/tests/a.rs", 2),
                &not_allowed("crates/abi/tests/b.rs", 1),
            ])
        );
    }

    /// The directory to read for the real-tree tests: `CHECK_UNSAFE_TEST_ROOT` (a CRLF copy of
    /// the tree, say) or this crate's directory.
    fn real_dir() -> PathBuf {
        std::env::var_os("CHECK_UNSAFE_TEST_ROOT")
            .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from)
    }

    #[test]
    fn check_unsafe_passes_the_real_tree() {
        // Mutation: a check that cannot pass on this tree. `load` must find all five members
        // and their files.
        let tree = load(&real_dir()).expect("the workspace loads");
        let names: Vec<&str> = tree.members.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["abi", "hw", "kernel", "kernel-image", "xtask"]);
        assert!(tree.files.iter().any(|(p, _)| p == "crates/hw/src/lib.rs"));
        assert!(
            tree.files
                .iter()
                .any(|(p, _)| p == "xtask/src/check_unsafe.rs")
        );
        assert_eq!(lines(&tree), Vec::<String>::new());
    }

    #[test]
    fn check_unsafe_loads_the_same_tree_from_any_directory() {
        // xtask-1. Mutation: reading relative to the current directory instead of the workspace.
        let from_crate = load(&real_dir()).expect("loads from the crate directory");
        let from_src = load(&real_dir().join("src")).expect("loads from a subdirectory");
        let from_member =
            load(&real_dir().join("../crates/hw/src")).expect("loads from another member");
        assert_eq!(from_crate, from_src);
        assert_eq!(from_crate, from_member);
    }
}

//! `cargo xtask fetch-limine`: downloads the pinned Limine binary release and extracts the one
//! file `run` needs, `BOOTX64.EFI`, into `target/limine/` (spec 022 section 4.1, R4).
//!
//! This is the only network use of the chunk. Only `Command::FetchLimine` calls [`run`]; `build`,
//! `run`, `test` and `ci` never do, and a test of `main.rs` says so. The SHA-256 below was
//! measured by the maintainer on 2026-12-15 from the first download (trust on first use); the
//! release's `.sig` file is not checked.

use std::path::{Path, PathBuf};

use crate::refs::{curl_args, place, writable};

/// The release asset of Limine v12.11.2.
const LIMINE_URL: &str =
    "https://github.com/Limine-Bootloader/Limine/releases/download/v12.11.2/limine-binary.tar.gz";

/// The SHA-256 of that asset, checked before anything is extracted.
const LIMINE_SHA256: &str = "d799cc87cf633ee25911a6c521b57700c01046443e5bc63e7e58fd84f21f2d4f";

/// The one archive member that is extracted, by file name; its path inside the archive is found
/// by listing, not assumed.
const MEMBER: &str = "BOOTX64.EFI";

const ARCHIVE: &str = "limine-binary.tar.gz";
const EXTRACT_DIR: &str = "extract";

/// `text` with control characters escaped (lesson xtask-10): archive and `tar` output are
/// untrusted and go into messages the maintainer reads.
fn escape(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            if c.is_control() && c != '\n' && c != '\t' {
                c.escape_debug().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect()
}

/// The real download: `curl` with the `refs` argument list (HTTPS only, size and time limits),
/// never through a shell.
fn curl_download(url: &str, out: &Path) -> Result<(), String> {
    let status = std::process::Command::new("curl")
        .args(curl_args(url, out))
        .stdin(std::process::Stdio::null())
        .status()
        .map_err(|e| format!("cannot start `curl`: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`curl` failed ({status}) for {url}"))
    }
}

/// Runs host `tar` with `args` and returns its stdout; a failure carries its escaped stderr.
fn tar(args: &[&std::ffi::OsStr]) -> Result<String, String> {
    let out = std::process::Command::new("tar")
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("cannot start `tar`: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!(
            "`tar` failed ({}): {}",
            out.status,
            escape(String::from_utf8_lossy(&out.stderr).trim())
        ))
    }
}

/// The path of the one member of `listing` (`tar -t` output) whose file name is [`MEMBER`].
fn find_member(listing: &str) -> Result<&str, String> {
    let mut found = listing.lines().filter(|line| {
        Path::new(line.trim_end_matches('/'))
            .file_name()
            .is_some_and(|n| n == MEMBER)
    });
    match (found.next(), found.next()) {
        (Some(one), None) => Ok(one),
        (None, _) => Err(format!("the archive has no member named {MEMBER}")),
        (Some(_), Some(_)) => Err(format!(
            "the archive has more than one member named {MEMBER}; refusing to pick one"
        )),
    }
}

/// Downloads `url` into `dir` through `download`, verifies it against `sha256`, then extracts
/// only [`MEMBER`] (found by listing the archive) into a fresh empty directory and moves it to
/// `dir/BOOTX64.EFI`. A wrong digest deletes the download and fails.
fn fetch(
    dir: &Path,
    url: &str,
    sha256: &str,
    download: &dyn Fn(&str, &Path) -> Result<(), String>,
) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let dir =
        std::fs::canonicalize(dir).map_err(|e| format!("cannot resolve {}: {e}", dir.display()))?;
    let archive = dir.join(ARCHIVE);
    let part = dir.join(format!("{ARCHIVE}.part"));
    let extract = dir.join(EXTRACT_DIR);
    let binary = dir.join(MEMBER);
    for path in [&archive, &part, &binary] {
        writable(&dir, path)?;
    }
    writable(&dir, &extract)?;
    drop(std::fs::remove_file(&part));
    if let Err(e) = download(url, &part) {
        drop(std::fs::remove_file(&part));
        return Err(e);
    }
    place(&part, &archive, sha256)?;

    let listing = tar(&["-tzf".as_ref(), archive.as_os_str()])?;
    let member = find_member(&listing).map_err(|e| escape(&e))?;

    drop(std::fs::remove_dir_all(&extract));
    std::fs::create_dir(&extract)
        .map_err(|e| format!("cannot create {}: {e}", extract.display()))?;
    let result = extract_member(&archive, &extract, member, &binary);
    drop(std::fs::remove_dir_all(&extract));
    result
}

/// Extracts exactly `member` from `archive` into the empty `extract` and moves it to `binary`.
fn extract_member(
    archive: &Path,
    extract: &Path,
    member: &str,
    binary: &Path,
) -> Result<(), String> {
    tar(&[
        "-xzf".as_ref(),
        archive.as_os_str(),
        "-C".as_ref(),
        extract.as_os_str(),
        "--".as_ref(),
        member.as_ref(),
    ])?;
    let extracted = extract.join(member);
    let kind = std::fs::symlink_metadata(&extracted)
        .map_err(|e| format!("{} was not extracted: {e}", escape(member)))?;
    if !kind.is_file() {
        return Err(format!(
            "{} is not a regular file in the archive; refusing it",
            escape(member)
        ));
    }
    std::fs::rename(&extracted, binary).map_err(|e| {
        format!(
            "cannot move {} to {}: {e}",
            extracted.display(),
            binary.display()
        )
    })
}

/// Where `fetch-limine` leaves the binary: `<root>/target/limine`.
fn target_dir(root: &Path) -> PathBuf {
    root.join("target").join("limine")
}

/// Runs `cargo xtask fetch-limine`.
pub(crate) fn run() -> Result<(), String> {
    let root = crate::doctor::repository_root(&crate::doctor::SystemRunner)?;
    let dir = target_dir(&root);
    fetch(&dir, LIMINE_URL, LIMINE_SHA256, &curl_download)?;
    println!("ok {}", dir.join(MEMBER).display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::fs;
    use std::path::{Path, PathBuf};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("xtask-limine-{name}-{}", std::process::id()));
        drop(fs::remove_dir_all(&dir));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A gzip tar of `files` (relative path, bytes) built with the host `tar`, at `dest`.
    fn make_archive(work: &Path, dest: &Path, files: &[(&str, &str)]) {
        let src = work.join("src");
        drop(fs::remove_dir_all(&src));
        for (path, bytes) in files {
            let file = src.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, bytes).unwrap();
        }
        let status = std::process::Command::new("tar")
            .arg("-czf")
            .arg(dest)
            .arg("-C")
            .arg(&src)
            .arg(".")
            .status()
            .unwrap();
        assert!(status.success());
    }

    fn sha_of(path: &Path) -> String {
        crate::refs::digest_of(path).unwrap()
    }

    /// A downloader that copies `archive` to the output and records the url it was given.
    fn fake<'a>(
        archive: &'a Path,
        urls: &'a RefCell<Vec<String>>,
    ) -> impl Fn(&str, &Path) -> Result<(), String> + 'a {
        move |url, out| {
            urls.borrow_mut().push(url.to_string());
            fs::copy(archive, out).map(drop).map_err(|e| e.to_string())
        }
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn the_pin_is_a_lowercase_sha256_and_the_url_is_the_https_release() {
        assert_eq!(LIMINE_SHA256.len(), 64);
        assert!(
            LIMINE_SHA256
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        );
        assert_eq!(
            LIMINE_SHA256,
            "d799cc87cf633ee25911a6c521b57700c01046443e5bc63e7e58fd84f21f2d4f"
        );
        assert_eq!(
            LIMINE_URL,
            "https://github.com/Limine-Bootloader/Limine/releases/download/v12.11.2/limine-binary.tar.gz"
        );
    }

    #[test]
    fn a_wrong_digest_fails_and_deletes_the_download() {
        let work = scratch("wrong");
        let archive = work.join("a.tar.gz");
        make_archive(&work, &archive, &[("limine/BOOTX64.EFI", "efi")]);
        let dir = work.join("limine-out");
        let urls = RefCell::new(Vec::new());
        let wrong = "0".repeat(64);
        let err = fetch(&dir, "https://x/y.tar.gz", &wrong, &fake(&archive, &urls)).unwrap_err();
        assert!(err.contains("checksum mismatch"), "{err}");
        assert_eq!(*urls.borrow(), ["https://x/y.tar.gz"]);
        // Nothing of the download is left: not the archive, not its temporary name, no binary.
        assert_eq!(names(&dir), Vec::<String>::new());
        drop(fs::remove_dir_all(&work));
    }

    #[test]
    fn a_right_digest_extracts_only_the_one_member() {
        let work = scratch("right");
        let archive = work.join("a.tar.gz");
        make_archive(
            &work,
            &archive,
            &[
                ("limine/BOOTX64.EFI", "the-efi"),
                ("limine/BOOTIA32.EFI", "other"),
                ("limine/LICENSE", "text"),
                ("3RDPARTY.md", "text"),
            ],
        );
        let dir = work.join("limine-out");
        let urls = RefCell::new(Vec::new());
        fetch(&dir, "u", &sha_of(&archive), &fake(&archive, &urls)).unwrap();
        assert_eq!(
            fs::read_to_string(dir.join("BOOTX64.EFI")).unwrap(),
            "the-efi"
        );
        // The verified archive and the binary, and no other member anywhere.
        assert_eq!(names(&dir), ["BOOTX64.EFI", "limine-binary.tar.gz"]);
        drop(fs::remove_dir_all(&work));
    }

    #[test]
    fn extraction_starts_from_a_fresh_empty_directory() {
        let work = scratch("fresh");
        let archive = work.join("a.tar.gz");
        make_archive(&work, &archive, &[("BOOTX64.EFI", "new")]);
        let dir = work.join("limine-out");
        // A stale extraction directory and a stale temporary download from a killed run.
        fs::create_dir_all(dir.join("extract/sub")).unwrap();
        fs::write(dir.join("extract/sub/stale"), "x").unwrap();
        fs::write(dir.join("limine-binary.tar.gz.part"), "junk").unwrap();
        fs::write(dir.join("BOOTX64.EFI"), "old").unwrap();
        let urls = RefCell::new(Vec::new());
        fetch(&dir, "u", &sha_of(&archive), &fake(&archive, &urls)).unwrap();
        assert_eq!(fs::read_to_string(dir.join("BOOTX64.EFI")).unwrap(), "new");
        assert_eq!(names(&dir), ["BOOTX64.EFI", "limine-binary.tar.gz"]);
        drop(fs::remove_dir_all(&work));
    }

    #[test]
    fn a_missing_member_is_an_error_and_leaves_no_binary() {
        let work = scratch("missing");
        let archive = work.join("a.tar.gz");
        make_archive(
            &work,
            &archive,
            &[("limine/BOOTIA32.EFI", "x"), ("sub/BOOTX64.EFI.sig", "y")],
        );
        let dir = work.join("limine-out");
        let urls = RefCell::new(Vec::new());
        let err = fetch(&dir, "u", &sha_of(&archive), &fake(&archive, &urls)).unwrap_err();
        assert!(err.contains("BOOTX64.EFI"), "{err}");
        assert!(!dir.join("BOOTX64.EFI").exists());
        assert!(!dir.join("extract").exists());
        drop(fs::remove_dir_all(&work));
    }

    #[test]
    fn two_members_of_that_name_are_an_error() {
        let work = scratch("two");
        let archive = work.join("a.tar.gz");
        make_archive(
            &work,
            &archive,
            &[("a/BOOTX64.EFI", "1"), ("b/BOOTX64.EFI", "2")],
        );
        let dir = work.join("limine-out");
        let urls = RefCell::new(Vec::new());
        let err = fetch(&dir, "u", &sha_of(&archive), &fake(&archive, &urls)).unwrap_err();
        assert!(err.contains("more than one"), "{err}");
        assert!(!dir.join("BOOTX64.EFI").exists());
        drop(fs::remove_dir_all(&work));
    }

    #[cfg(unix)]
    #[test]
    fn a_member_that_is_a_symlink_is_refused() {
        let work = scratch("symlink");
        let archive = work.join("a.tar.gz");
        make_archive(&work, &archive, &[("real", "x")]);
        // Rebuild with a symlink named BOOTX64.EFI.
        let src = work.join("src");
        std::os::unix::fs::symlink("/etc/hosts", src.join("BOOTX64.EFI")).unwrap();
        let status = std::process::Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(&src)
            .arg(".")
            .status()
            .unwrap();
        assert!(status.success());
        let dir = work.join("limine-out");
        let urls = RefCell::new(Vec::new());
        let err = fetch(&dir, "u", &sha_of(&archive), &fake(&archive, &urls)).unwrap_err();
        assert!(err.contains("regular file"), "{err}");
        assert!(!dir.join("BOOTX64.EFI").exists());
        drop(fs::remove_dir_all(&work));
    }

    #[test]
    fn a_failed_download_is_an_error_and_leaves_nothing() {
        let work = scratch("net");
        let dir = work.join("limine-out");
        let down = |_: &str, out: &Path| {
            fs::write(out, "partial").unwrap();
            Err("network down".to_string())
        };
        let err = fetch(&dir, "u", LIMINE_SHA256, &down).unwrap_err();
        assert!(err.contains("network down"), "{err}");
        assert_eq!(names(&dir), Vec::<String>::new());
        drop(fs::remove_dir_all(&work));
    }

    #[test]
    fn escape_turns_control_characters_into_text() {
        assert_eq!(escape("a\nb\u{1b}[31m\r"), "a\nb\\u{1b}[31m\\r");
    }
}

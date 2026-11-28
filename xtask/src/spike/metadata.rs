//! A spike's run metadata (`[[package.metadata.spike.run]]`), parsed and checked against the
//! closed key sets and the QEMU allowlist of spec M0.4 section 4.3.

/// The CPU architecture a run builds and boots for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Arch {
    Aarch64,
    Riscv64,
}

impl Arch {
    /// The cargo target triple the spike is built for.
    pub(crate) fn triple(self) -> &'static str {
        match self {
            Self::Aarch64 => "aarch64-unknown-none",
            Self::Riscv64 => "riscv64gc-unknown-none-elf",
        }
    }

    /// The QEMU system emulator that boots it.
    pub(crate) fn qemu_program(self) -> &'static str {
        match self {
            Self::Aarch64 => "qemu-system-aarch64",
            Self::Riscv64 => "qemu-system-riscv64",
        }
    }

    /// The name used in the metadata.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Aarch64 => "aarch64",
            Self::Riscv64 => "riscv64",
        }
    }
}

/// One checked run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Run {
    pub(crate) name: String,
    pub(crate) arch: Arch,
    pub(crate) qemu: Vec<String>,
    pub(crate) marker: String,
    pub(crate) deadline_secs: u64,
    /// Sorted.
    pub(crate) features: Vec<String>,
}

/// What a build depends on: runs with the same variant share one build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Variant {
    pub(crate) arch: Arch,
    pub(crate) features: Vec<String>,
}

impl Variant {
    /// The build directory name, such as `riscv64+nobios`.
    pub(crate) fn dir_name(&self) -> String {
        let mut s = self.arch.as_str().to_string();
        for f in &self.features {
            s.push('+');
            s.push_str(f);
        }
        s
    }
}

/// The QEMU flags a run may give (spec 4.3). Each is here because a spike needs to choose it and
/// it opens no way to a debugger, monitor, display, disk, network or device (CONTRIBUTING's QEMU
/// rules 1 to 6); the fixed flags of `qemu::COMMON` come first and these only add to them.
pub(crate) const QEMU_FLAGS: &[&str] = &[
    "-M",       // the machine: a spike must pick the board and its CPU-feature switches
    "-machine", // the long spelling of `-M`
    "-cpu",     // the CPU model decides which features the entry state can show
    "-accel",   // `hvf` versus `tcg` is the point of some measurements
    "-smp",     // core count, for spikes about secondary cores
    "-m",       // RAM size, for spikes about memory maps
    "-bios",    // `default` (firmware) versus `none` (straight to the kernel) on riscv64
];

/// The `-machine` properties a run may set (spec 4.3); none names a file or a device.
pub(crate) const MACHINE_KEYS: &[&str] = &[
    "virtualization", // aarch64: boot at EL2
    "secure",         // aarch64: boot with EL3 and secure state
    "gic-version",    // aarch64: interrupt controller generation
    "aia",            // riscv64: the advanced interrupt architecture
];

const RUN_KEYS: [&str; 6] = [
    "name",
    "arch",
    "qemu",
    "marker",
    "deadline_secs",
    "features",
];
const REQUIRED_KEYS: [&str; 5] = ["name", "arch", "qemu", "marker", "deadline_secs"];

/// Names a finding: the spike and, when there is one, the run.
struct Ctx<'a> {
    topic: &'a str,
    run: Option<String>,
    findings: Vec<String>,
}

impl Ctx<'_> {
    fn add(&mut self, what: &str) {
        let who = match &self.run {
            Some(r) => format!("spike `{}`, run `{r}`", self.topic),
            None => format!("spike `{}`", self.topic),
        };
        self.findings.push(format!("{who}: {what}"));
    }
}

/// `[a-z0-9][a-z0-9-]*` (a run name), or with `_` too (a feature name).
pub(crate) fn valid_name(s: &str, underscore: bool) -> bool {
    let mut chars = s.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && chars.all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || (underscore && c == '_')
        })
}

/// Parse and check `manifest`; every finding is reported, each naming the spike, run and key.
pub(crate) fn parse(topic: &str, manifest: &str) -> Result<Vec<Run>, Vec<String>> {
    let mut cx = Ctx {
        topic,
        run: None,
        findings: Vec::new(),
    };
    let runs = parse_into(&mut cx, manifest);
    if cx.findings.is_empty() {
        Ok(runs)
    } else {
        Err(cx.findings)
    }
}

fn parse_into(cx: &mut Ctx<'_>, manifest: &str) -> Vec<Run> {
    let doc: toml::Table = match toml::from_str(manifest) {
        Ok(v) => v,
        Err(e) => {
            cx.add(&format!("Cargo.toml does not parse: {e}"));
            return Vec::new();
        }
    };
    let spike = doc
        .get("package")
        .and_then(|p| p.get("metadata"))
        .and_then(|m| m.get("spike"));
    let Some(spike) = spike else {
        cx.add("no `[[package.metadata.spike.run]]` table: a spike needs at least one run");
        return Vec::new();
    };
    let Some(spike) = spike.as_table() else {
        cx.add("key `package.metadata.spike` must be a table");
        return Vec::new();
    };
    for k in spike.keys().filter(|k| *k != "run") {
        cx.add(&format!(
            "unknown key `{k}` in `package.metadata.spike` (only `run` is allowed)"
        ));
    }
    let Some(list) = spike.get("run") else {
        cx.add("no `[[package.metadata.spike.run]]` table: a spike needs at least one run");
        return Vec::new();
    };
    let Some(list) = list.as_array() else {
        cx.add("key `run` must be an array of tables (`[[package.metadata.spike.run]]`)");
        return Vec::new();
    };
    if list.is_empty() {
        cx.add("no run in `package.metadata.spike.run`: a spike needs at least one run");
    }
    let mut runs: Vec<Run> = Vec::new();
    for (i, v) in list.iter().enumerate() {
        let Some(t) = v.as_table() else {
            cx.run = Some(format!("#{}", i + 1));
            cx.add("a run must be a table");
            continue;
        };
        cx.run = Some(match t.get("name").and_then(toml::Value::as_str) {
            Some(n) => n.to_string(),
            None => format!("#{}", i + 1),
        });
        if let Some(run) = parse_run(cx, t) {
            if runs.iter().any(|r| r.name == run.name) {
                cx.add(&format!("key `name`: duplicate run name `{}`", run.name));
            } else {
                runs.push(run);
            }
        }
    }
    cx.run = None;
    runs
}

fn parse_run(cx: &mut Ctx<'_>, t: &toml::Table) -> Option<Run> {
    let before = cx.findings.len();
    for k in t.keys().filter(|k| !RUN_KEYS.contains(&k.as_str())) {
        cx.add(&format!(
            "unknown key `{k}` (allowed: {})",
            RUN_KEYS.join(", ")
        ));
    }
    for k in REQUIRED_KEYS.iter().filter(|k| !t.contains_key(**k)) {
        cx.add(&format!("missing key `{k}`"));
    }
    let name = string_key(cx, t, "name").unwrap_or_default();
    if t.contains_key("name") && !valid_name(&name, false) {
        cx.add(&format!(
            "key `name`: `{name}` must match [a-z0-9][a-z0-9-]*"
        ));
    }
    let arch = string_key(cx, t, "arch").and_then(|a| match a.as_str() {
        "aarch64" => Some(Arch::Aarch64),
        "riscv64" => Some(Arch::Riscv64),
        _ => {
            cx.add(&format!("key `arch`: `{a}` must be `aarch64` or `riscv64`"));
            None
        }
    });
    let marker = string_key(cx, t, "marker").unwrap_or_default();
    if t.contains_key("marker") && marker.is_empty() {
        cx.add("key `marker`: must not be empty");
    }
    let deadline_secs = match t.get("deadline_secs") {
        None => 0,
        Some(toml::Value::Integer(n)) if (1..=300).contains(n) => {
            u64::try_from(*n).unwrap_or_default()
        }
        Some(toml::Value::Integer(n)) => {
            cx.add(&format!("key `deadline_secs`: `{n}` must be 1 to 300"));
            0
        }
        Some(_) => {
            cx.add("key `deadline_secs`: must be an integer");
            0
        }
    };
    let qemu = match t.get("qemu") {
        None => Vec::new(),
        Some(v) => check_qemu(cx, v),
    };
    let features = match t.get("features") {
        None => Vec::new(),
        Some(v) => check_features(cx, v),
    };
    if cx.findings.len() != before {
        return None;
    }
    Some(Run {
        name,
        arch: arch?,
        qemu,
        marker,
        deadline_secs,
        features,
    })
}

/// The string at `key`, or a finding if it is there with another type.
fn string_key(cx: &mut Ctx<'_>, t: &toml::Table, key: &str) -> Option<String> {
    let v = t.get(key)?;
    if let toml::Value::String(s) = v {
        return Some(s.clone());
    }
    cx.add(&format!("key `{key}`: must be a string"));
    None
}

fn check_features(cx: &mut Ctx<'_>, v: &toml::Value) -> Vec<String> {
    let Some(items) = v.as_array() else {
        cx.add("key `features`: must be an array of strings");
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for item in items {
        let Some(f) = item.as_str() else {
            cx.add("key `features`: every item must be a string");
            continue;
        };
        if !valid_name(f, true) {
            cx.add(&format!(
                "key `features`: `{f}` must match [a-z0-9][a-z0-9_-]*"
            ));
        } else if out.iter().any(|o| o == f) {
            cx.add(&format!("key `features`: duplicate feature `{f}`"));
        } else {
            out.push(f.to_string());
        }
    }
    out.sort();
    out
}

fn check_qemu(cx: &mut Ctx<'_>, v: &toml::Value) -> Vec<String> {
    let Some(items) = v.as_array() else {
        cx.add("key `qemu`: must be an array of strings");
        return Vec::new();
    };
    let mut args: Vec<String> = Vec::new();
    for item in items {
        match item.as_str() {
            Some(s) => args.push(s.to_string()),
            None => cx.add("key `qemu`: every item must be a string"),
        }
    }
    if args.len() != items.len() {
        return args; // the pairs cannot be read
    }
    let mut machines = 0;
    let mut seen: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let value = args
            .get(i + 1)
            .filter(|a| !QEMU_FLAGS.contains(&a.as_str()));
        if !QEMU_FLAGS.contains(&flag) {
            cx.add(&format!(
                "qemu argument `{flag}` is not allowed (allowed flags: {})",
                QEMU_FLAGS.join(", ")
            ));
            i += if value.is_some() { 2 } else { 1 };
            continue;
        }
        if matches!(flag, "-M" | "-machine") {
            machines += 1; // repeats are one finding, below
        } else if seen.contains(&flag) {
            cx.add(&format!("qemu argument `{flag}` is given more than once"));
        } else {
            seen.push(flag);
        }
        let Some(value) = value else {
            cx.add(&format!("qemu argument `{flag}` has no value"));
            i += 1;
            continue;
        };
        i += 2;
        if value.contains(['/', '\\']) || value.contains("..") {
            cx.add(&format!(
                "qemu argument `{flag}`: value `{value}` must not contain a path (`/`, `\\`, `..`)"
            ));
        } else if let Err(why) = check_value(flag, value) {
            cx.add(&format!("qemu argument `{flag}`: value `{value}` {why}"));
        }
    }
    if machines != 1 {
        cx.add(&format!(
            "key `qemu`: needs exactly one machine flag (`-M` or `-machine`), found {machines}"
        ));
    }
    args
}

/// Check one flag's value against its rule in spec 4.3.
fn check_value(flag: &str, value: &str) -> Result<(), String> {
    match flag {
        "-M" | "-machine" => {
            let (head, opts) = split_opts(value);
            if head != "virt" {
                return Err("must be `virt`, optionally with `,key=value` items".into());
            }
            check_opts(opts, Some(MACHINE_KEYS))
        }
        "-cpu" => {
            let (head, opts) = split_opts(value);
            if !is_word(head) {
                return Err("must start with a CPU model name".into());
            }
            check_opts(opts, None)
        }
        "-accel" => {
            let (head, opts) = split_opts(value);
            if !matches!(head, "hvf" | "tcg") {
                return Err("must be `hvf` or `tcg`, optionally with `,key=value` items".into());
            }
            check_opts(opts, None)
        }
        "-smp" => match value.parse::<u32>() {
            Ok(n) if n > 0 && value.bytes().all(|b| b.is_ascii_digit()) => Ok(()),
            _ => Err("must be a positive integer".into()),
        },
        "-m" => {
            let digits = value.trim_end_matches(['K', 'M', 'G']);
            let unit = value.len() - digits.len() == 1;
            match digits.parse::<u32>() {
                Ok(n) if unit && n > 0 && digits.bytes().all(|b| b.is_ascii_digit()) => Ok(()),
                _ => Err("must be a size such as `256M` or `1G`".into()),
            }
        }
        "-bios" => match value {
            "default" | "none" => Ok(()),
            _ => Err("must be `default` or `none`".into()),
        },
        _ => Err("has no rule".into()),
    }
}

fn split_opts(value: &str) -> (&str, &str) {
    value.split_once(',').unwrap_or((value, ""))
}

fn is_word(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+'))
}

/// `key=value` items separated by commas; `keys`, when given, is the closed set of keys.
fn check_opts(opts: &str, keys: Option<&[&str]>) -> Result<(), String> {
    if opts.is_empty() {
        return Ok(());
    }
    for item in opts.split(',') {
        let Some((k, v)) = item.split_once('=') else {
            return Err(format!("has item `{item}` that is not `key=value`"));
        };
        if !is_word(k) || !is_word(v) {
            return Err(format!("has item `{item}` that is not `key=value`"));
        }
        if keys.is_some_and(|ks| !ks.contains(&k)) {
            return Err(format!("has key `{k}` outside the allowed machine keys"));
        }
    }
    Ok(())
}

/// The distinct build variants of `runs`, in first-appearance order.
pub(crate) fn variants(runs: &[Run]) -> Vec<Variant> {
    let mut out: Vec<Variant> = Vec::new();
    for r in runs {
        let v = Variant {
            arch: r.arch,
            features: r.features.clone(),
        };
        if !out.contains(&v) {
            out.push(v);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    const GOOD: [(&str, &str); 5] = [
        ("name", "\"r1\""),
        ("arch", "\"aarch64\""),
        ("qemu", "[\"-M\", \"virt\"]"),
        ("marker", "\"DONE\""),
        ("deadline_secs", "10"),
    ];

    /// A manifest with one run: the good keys, with `over` replacing or adding keys.
    fn manifest(over: &[(&str, &str)]) -> String {
        let mut s = String::from("[package]\nname = \"demo\"\n[[package.metadata.spike.run]]\n");
        for (k, v) in GOOD {
            let v = over.iter().find(|(ok, _)| *ok == k).map_or(v, |(_, ov)| ov);
            writeln!(s, "{k} = {v}").expect("writing to a String");
        }
        for (k, v) in over {
            if !GOOD.iter().any(|(gk, _)| gk == k) {
                writeln!(s, "{k} = {v}").expect("writing to a String");
            }
        }
        s
    }

    fn qemu(args: &str) -> String {
        manifest(&[("qemu", &format!("[{args}]"))])
    }

    /// The findings; panics if `m` is accepted.
    fn refused(m: &str) -> Vec<String> {
        parse("demo", m).expect_err("must be refused")
    }

    /// Exactly one finding, naming the spike, the run and every word in `names`.
    fn one_finding(m: &str, names: &[&str]) {
        let f = refused(m);
        assert_eq!(f.len(), 1, "{f:?}");
        for n in ["demo", "run"].iter().chain(names) {
            assert!(f[0].contains(n), "{n:?} not in {:?}", f[0]);
        }
    }

    fn runs(m: &str) -> Vec<Run> {
        parse("demo", m).expect("accepted")
    }

    #[test]
    fn accepts_a_good_run() {
        let r = runs(&manifest(&[("features", "[\"b\", \"a\"]")]));
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].name, "r1");
        assert_eq!(r[0].arch, Arch::Aarch64);
        assert_eq!(r[0].qemu, ["-M", "virt"]);
        assert_eq!(r[0].deadline_secs, 10);
        assert_eq!(r[0].features, ["a", "b"]);
    }

    #[test]
    fn accepts_entry_state() {
        let r = runs(include_str!("../../../spikes/entry-state/Cargo.toml"));
        let names: Vec<_> = r.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "aarch64-tcg",
                "aarch64-hvf",
                "riscv64-opensbi",
                "riscv64-nobios"
            ]
        );
        assert_eq!(r[3].features, ["nobios"]);
        assert_eq!(variants(&r).len(), 3);
    }

    #[test]
    fn accepts_allowed_flags() {
        for q in [
            "\"-machine\", \"virt,virtualization=on,gic-version=3\"",
            "\"-M\", \"virt,secure=on\", \"-cpu\", \"cortex-a57,pauth-impdef=on\"",
            "\"-M\", \"virt,aia=aplic-imsic\", \"-accel\", \"tcg,thread=single\"",
            "\"-M\", \"virt\", \"-smp\", \"4\", \"-m\", \"1G\", \"-bios\", \"none\"",
        ] {
            runs(&qemu(q));
        }
    }

    #[test]
    fn unparsable_manifest() {
        let f = refused("[package");
        assert!(f[0].contains("demo"), "{f:?}");
    }

    #[test]
    fn unknown_key_in_spike_table() {
        let m = format!("{}[package.metadata.spike]\nextra = 1\n", manifest(&[]));
        // `run` must be the only key, so a second key is refused even beside the run array.
        let f = refused(&m);
        assert!(
            f.iter().any(|x| x.contains("demo") && x.contains("extra")),
            "{f:?}"
        );
    }

    #[test]
    fn unknown_key_in_run() {
        one_finding(&manifest(&[("gdb", "true")]), &["`gdb`"]);
    }

    #[test]
    fn missing_key_in_run() {
        let m = "[package]\nname = \"d\"\n[[package.metadata.spike.run]]\nname = \"r1\"\n";
        let f = refused(m);
        for k in ["arch", "qemu", "marker", "deadline_secs"] {
            assert!(
                f.iter().any(|x| x.contains(k) && x.contains("r1")),
                "{k}: {f:?}"
            );
        }
    }

    #[test]
    fn wrong_type_for_each_key() {
        for (k, v) in [
            ("name", "5"),
            ("arch", "1"),
            ("qemu", "\"-M virt\""),
            ("marker", "[\"x\"]"),
            ("deadline_secs", "\"10\""),
            ("features", "\"a\""),
        ] {
            let f = refused(&manifest(&[(k, v)]));
            assert!(
                f.iter().any(|x| x.contains("demo")
                    && x.contains("run")
                    && x.contains(&format!("`{k}`"))),
                "{k}: {f:?}"
            );
        }
        one_finding(&qemu("\"-M\", 5"), &["`qemu`"]);
        one_finding(&manifest(&[("features", "[1]")]), &["`features`"]);
    }

    #[test]
    fn bad_run_name() {
        for n in ["Bad", "-x", "a_b", ""] {
            one_finding(&manifest(&[("name", &format!("\"{n}\""))]), &["`name`"]);
        }
    }

    #[test]
    fn duplicate_run_name() {
        let m = format!(
            "{0}{0}",
            manifest(&[]).replace("[package]\nname = \"demo\"\n", "")
        );
        let m = format!("[package]\nname = \"demo\"\n{m}");
        one_finding(&m, &["`name`", "r1", "duplicate"]);
    }

    #[test]
    fn bad_arch() {
        one_finding(&manifest(&[("arch", "\"x86_64\"")]), &["`arch`", "x86_64"]);
    }

    #[test]
    fn deadline_0_and_301() {
        for d in ["0", "301", "-1"] {
            one_finding(&manifest(&[("deadline_secs", d)]), &["`deadline_secs`", d]);
        }
        runs(&manifest(&[("deadline_secs", "1")]));
        runs(&manifest(&[("deadline_secs", "300")]));
    }

    #[test]
    fn empty_marker() {
        one_finding(&manifest(&[("marker", "\"\"")]), &["`marker`"]);
    }

    #[test]
    fn bad_feature_name() {
        for n in ["Nobios", "-a", "a b", ""] {
            one_finding(
                &manifest(&[("features", &format!("[\"{n}\"]"))]),
                &["`features`"],
            );
        }
    }

    #[test]
    fn duplicate_feature() {
        one_finding(
            &manifest(&[("features", "[\"a\", \"a\"]")]),
            &["`features`", "duplicate"],
        );
    }

    #[test]
    fn no_runs() {
        for m in [
            "[package]\nname = \"d\"\n",
            "[package]\nname = \"d\"\n[package.metadata.spike]\nrun = []\n",
            "[package]\nname = \"d\"\n[package.metadata]\n",
        ] {
            let f = refused(m);
            assert!(f[0].contains("demo") && f[0].contains("run"), "{f:?}");
        }
    }

    #[test]
    fn disallowed_flags() {
        for flag in [
            "-gdb", "-s", "-vnc", "-drive", "-netdev", "-device", "-serial", "-kernel", "-name",
            "-nic", "-monitor", "-qmp", "-chardev", "-display",
        ] {
            let m = qemu(&format!("\"-M\", \"virt\", \"{flag}\", \"x\""));
            one_finding(&m, &[&format!("`{flag}`")]);
        }
    }

    #[test]
    fn flag_without_value() {
        one_finding(&qemu("\"-M\", \"virt\", \"-cpu\""), &["`-cpu`", "value"]);
        one_finding(&qemu("\"-M\", \"-cpu\", \"max\""), &["`-M`", "value"]);
        one_finding(&qemu("\"-M\", \"virt\", \"-s\""), &["`-s`"]);
    }

    #[test]
    fn machine_not_virt() {
        for v in ["q35", "virtx", ",virtualization=on", ""] {
            one_finding(
                &qemu(&format!("\"-M\", \"{v}\"")),
                &["`-M`", &format!("`{v}`")],
            );
        }
    }

    #[test]
    fn machine_key_outside_machine_keys() {
        one_finding(&qemu("\"-M\", \"virt,dumpdtb=x\""), &["`-M`", "dumpdtb"]);
        one_finding(
            &qemu("\"-machine\", \"virt,virtualization\""),
            &["`-machine`"],
        );
        one_finding(&qemu("\"-M\", \"virt,secure=\""), &["`-M`"]);
    }

    #[test]
    fn bios_with_path() {
        for v in ["fw.bin", "a/b", "other"] {
            one_finding(
                &qemu(&format!("\"-M\", \"virt\", \"-bios\", \"{v}\"")),
                &["`-bios`"],
            );
        }
    }

    #[test]
    fn value_with_slash_backslash_or_dotdot() {
        for v in ["max,x=a/b", "max,x=a\\b", "max,x=..", "a..b"] {
            let m = qemu(&format!("\"-M\", \"virt\", \"-cpu\", {v:?}"));
            let f = refused(&m);
            assert!(
                f.iter()
                    .any(|x| x.contains("demo") && x.contains("run") && x.contains("`-cpu`")),
                "{v}: {f:?}"
            );
        }
        // Each character class is refused on its own, by the path rule and not by another one.
        for (v, ch) in [
            ("max,x=a/b", "/"),
            ("max,x=a\\b", "\\"),
            ("max,x=a..b", ".."),
        ] {
            let f = refused(&qemu(&format!("\"-M\", \"virt\", \"-cpu\", {v:?}")));
            assert!(f.iter().any(|x| x.contains("path")), "{ch}: {f:?}");
        }
    }

    #[test]
    fn no_machine_flag_and_two_machine_flags() {
        one_finding(&qemu("\"-cpu\", \"max\""), &["machine", "-M"]);
        one_finding(
            &qemu("\"-M\", \"virt\", \"-machine\", \"virt\""),
            &["machine"],
        );
        one_finding(&qemu("\"-M\", \"virt\", \"-M\", \"virt\""), &["machine"]);
    }

    #[test]
    fn repeated_flag() {
        for (flag, a, b) in [
            ("-m", "1G", "2G"),
            ("-cpu", "max", "max"),
            ("-bios", "none", "default"),
            ("-accel", "tcg", "tcg"),
            ("-smp", "1", "2"),
        ] {
            one_finding(
                &qemu(&format!(
                    "\"-M\", \"virt\", \"{flag}\", \"{a}\", \"{flag}\", \"{b}\""
                )),
                &[&format!("`{flag}`"), "more than once"],
            );
        }
    }

    #[test]
    fn bad_smp_and_m_values() {
        for v in ["0", "-1", "x", "1.5", ""] {
            one_finding(
                &qemu(&format!("\"-M\", \"virt\", \"-smp\", \"{v}\"")),
                &["`-smp`"],
            );
        }
        for v in ["256", "0M", "M", "1T", "1MB", "-1G"] {
            one_finding(
                &qemu(&format!("\"-M\", \"virt\", \"-m\", \"{v}\"")),
                &["`-m`"],
            );
        }
    }

    #[test]
    fn accel_other_than_hvf_or_tcg() {
        for v in ["kvm", "whpx", "", "tcgx"] {
            one_finding(
                &qemu(&format!("\"-M\", \"virt\", \"-accel\", \"{v}\"")),
                &["`-accel`"],
            );
        }
    }

    #[test]
    fn bad_cpu_value() {
        one_finding(&qemu("\"-M\", \"virt\", \"-cpu\", \"\""), &["`-cpu`"]);
        one_finding(
            &qemu("\"-M\", \"virt\", \"-cpu\", \"max,pauth\""),
            &["`-cpu`"],
        );
    }

    #[test]
    fn reports_every_finding() {
        let m = manifest(&[("arch", "\"x\""), ("deadline_secs", "0"), ("gdb", "1")]);
        assert_eq!(refused(&m).len(), 3);
    }

    fn run(arch: Arch, features: &[&str]) -> Run {
        Run {
            name: "r".into(),
            arch,
            qemu: vec![],
            marker: "m".into(),
            deadline_secs: 1,
            features: features.iter().map(|s| (*s).to_string()).collect(),
        }
    }

    #[test]
    fn variants_two_runs_one_variant() {
        let v = variants(&[run(Arch::Aarch64, &[]), run(Arch::Aarch64, &[])]);
        assert_eq!(v.len(), 1);
    }

    #[test]
    fn variants_feature_order_does_not_matter() {
        let m = format!(
            "{}{}",
            manifest(&[("features", "[\"b\", \"a\"]")]),
            manifest(&[("name", "\"r2\""), ("features", "[\"a\", \"b\"]")])
                .replace("[package]\nname = \"demo\"\n", "")
        );
        let r = runs(&m);
        assert_eq!(r.len(), 2);
        assert_eq!(variants(&r).len(), 1);
    }

    #[test]
    fn variants_two_variants_two_dir_names_in_order() {
        let v = variants(&[
            run(Arch::Riscv64, &["nobios"]),
            run(Arch::Aarch64, &[]),
            run(Arch::Riscv64, &["nobios"]),
        ]);
        let names: Vec<_> = v.iter().map(Variant::dir_name).collect();
        assert_eq!(names, ["riscv64+nobios", "aarch64"]);
    }

    #[test]
    fn dir_name_joins_features() {
        let v = Variant {
            arch: Arch::Riscv64,
            features: vec!["a".into(), "b".into()],
        };
        assert_eq!(v.dir_name(), "riscv64+a+b");
    }

    #[test]
    fn arch_names() {
        assert_eq!(Arch::Aarch64.triple(), "aarch64-unknown-none");
        assert_eq!(Arch::Riscv64.triple(), "riscv64gc-unknown-none-elf");
        assert_eq!(Arch::Aarch64.qemu_program(), "qemu-system-aarch64");
        assert_eq!(Arch::Riscv64.qemu_program(), "qemu-system-riscv64");
        assert_eq!(Arch::Riscv64.as_str(), "riscv64");
    }
}

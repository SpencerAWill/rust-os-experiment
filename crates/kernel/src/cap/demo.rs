//! The boot demo: a fixed run of table operations over 8 stack slots, one line per result.

use core::fmt::{self, Write};

use abi::Error;

use super::{Rights, Slot, Table};

/// Runs the demo, writing `cap: <operation> -> <result>` per step, then `cap: all checks passed`
/// if every result was the expected one, else `cap: FAIL <step>` (the step's number from 1).
///
/// # Errors
///
/// Returns `Err` if `out` does.
pub fn boot_demo(out: &mut dyn Write) -> fmt::Result {
    run(out, None)
}

/// What a step gives back: nothing, or one number.
type Outcome = Result<Option<u64>, Error>;

/// Writes the step's line and says whether the result was the expected one. The test hook `flip`
/// makes one step's expectation wrong.
///
/// # Errors
///
/// Returns `Err` if `out` does.
fn step(
    out: &mut dyn Write,
    n: usize,
    flip: Option<usize>,
    op: &str,
    actual: Outcome,
    expected: Outcome,
) -> Result<bool, fmt::Error> {
    write!(out, "cap: {op} -> ")?;
    match actual {
        Ok(None) => writeln!(out, "ok")?,
        Ok(Some(v)) => writeln!(out, "carved {v}")?,
        Err(e) => writeln!(out, "{e}")?,
    }
    let expected = if flip == Some(n) {
        Err(Error::Retry)
    } else {
        expected
    };
    let good = actual == expected;
    if !good {
        writeln!(out, "cap: FAIL {n}")?;
    }
    Ok(good)
}

/// The demo with a test hook: `flip` makes that step's expected value wrong.
///
/// # Errors
///
/// Returns `Err` if `out` does.
fn run(out: &mut dyn Write, flip: Option<usize>) -> fmt::Result {
    const OK: Outcome = Ok(None);
    let mut slots = [Slot::EMPTY; 8];
    let Ok(mut t) = Table::new(&mut slots) else {
        return writeln!(out, "cap: FAIL 0");
    };
    let rw_derive = Rights::READ.union(Rights::WRITE).union(Rights::DERIVE);

    let root = t.insert_root(0, 0x1000, 0x1000, Rights::ALL);
    if !step(
        out,
        1,
        flip,
        "insert root 0x1000+0x1000",
        root.map(|_| None),
        OK,
    )? {
        return Ok(());
    }
    let Ok(root) = root else { return Ok(()) };

    let child = t.derive(root, 1, 0, 0x400, rw_derive);
    if !step(
        out,
        2,
        flip,
        "derive offset 0+0x400 rw+derive",
        child.map(|_| None),
        OK,
    )? {
        return Ok(());
    }
    let Ok(child) = child else { return Ok(()) };

    let r = t.derive(root, 2, 0x200, 0x100, Rights::READ).map(|_| None);
    let want = Err(Error::OutsideSource);
    if !step(out, 3, flip, "derive offset 0x200+0x100 (overlap)", r, want)? {
        return Ok(());
    }
    let r = t.derive(child, 2, 0, 0x100, Rights::EXECUTE).map(|_| None);
    let want = Err(Error::RightsExceedSource);
    if !step(
        out,
        4,
        flip,
        "derive offset 0+0x100 execute (rights)",
        r,
        want,
    )? {
        return Ok(());
    }
    let r = t.delete(root).map(|()| None);
    let want = Err(Error::HasChildren);
    if !step(out, 5, flip, "delete root", r, want)? {
        return Ok(());
    }
    let r = t.inspect(root).map(|i| Some(i.carved));
    if !step(out, 6, flip, "inspect root", r, Ok(Some(0x400)))? {
        return Ok(());
    }
    let r = t.delete(child).map(|()| None);
    if !step(out, 7, flip, "delete child", r, OK)? {
        return Ok(());
    }
    let r = t.inspect(child).map(|i| Some(i.carved));
    let want = Err(Error::StaleReference);
    if !step(out, 8, flip, "inspect child (stale)", r, want)? {
        return Ok(());
    }
    let r = t.inspect(root).map(|i| Some(i.carved));
    if !step(out, 9, flip, "inspect root", r, Ok(Some(0)))? {
        return Ok(());
    }
    // xtask/src/image.rs waits for this exact line (`wait_markers`); change both together.
    writeln!(out, "cap: all checks passed")
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    extern crate std;
    use std::string::String;

    use super::*;

    #[test]
    fn demo_prints_every_line_and_the_pass_line() {
        let mut s = String::new();
        boot_demo(&mut s).unwrap();
        let want = "\
cap: insert root 0x1000+0x1000 -> ok
cap: derive offset 0+0x400 rw+derive -> ok
cap: derive offset 0x200+0x100 (overlap) -> range outside the source
cap: derive offset 0+0x100 execute (rights) -> rights exceed source
cap: delete root -> capability has children
cap: inspect root -> carved 1024
cap: delete child -> ok
cap: inspect child (stale) -> stale reference
cap: inspect root -> carved 0
cap: all checks passed
";
        assert_eq!(s, want);
    }

    #[test]
    fn a_wrong_result_prints_fail_and_no_pass_line() {
        for step in 1..=9 {
            let mut s = String::new();
            run(&mut s, Some(step)).unwrap();
            let last = s.lines().last().unwrap();
            assert_eq!(last, std::format!("cap: FAIL {step}"));
            assert!(!s.contains("all checks passed"));
            assert_eq!(s.lines().count(), step + 1);
        }
    }
}

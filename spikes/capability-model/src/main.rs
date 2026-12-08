//! Spike (chunk 014, spec §4.5): the capability model booted under QEMU on aarch64 and riscv64.
//! The scenario creates two domains, derives capabilities, revokes in steps and routes a fault,
//! printing one line per check, a result line, then `SPIKE DONE` only if every check passed.
//! It shows that the library builds and runs bare-metal with no allocator and no panic path on
//! these inputs; it adds no semantics the host tests do not already cover. This file holds no
//! `unsafe` (`deny(unsafe_code)`; ADR 0006 rule 2).

#![no_std]
#![no_main]
#![deny(unsafe_code)]

#[cfg(all(target_arch = "aarch64", not(feature = "psci")))]
compile_error!("aarch64 needs the feature `psci`");
#[cfg(all(target_arch = "riscv64", not(feature = "finisher")))]
compile_error!("riscv64 needs the feature `finisher` (run with -bios none)");

#[cfg(target_arch = "aarch64")]
#[allow(unsafe_code)]
mod aarch64;
#[allow(unsafe_code)]
mod guest;
#[cfg(target_arch = "riscv64")]
#[allow(unsafe_code)]
mod riscv64;
#[cfg(target_arch = "aarch64")]
use aarch64 as arch;
#[cfg(target_arch = "riscv64")]
use riscv64 as arch;

use capability_model::{
    CapError, CapRef, CapTable, Delivery, Domain, DomainError, Domains, MemError, Memory, Progress,
    Rights, Slot,
};
use guest::put_str;

/// Runs one check: prints its name and `ok` or `FAIL`, and clears `all` on failure.
fn check(all: &mut bool, name: &str, cond: bool) {
    put_str("check ");
    put_str(name);
    put_str(if cond { " ok\n" } else { " FAIL\n" });
    *all &= cond;
}

/// The scenario: two domains from supplied memory, a derivation tree revoked in steps, a fault.
fn scenario() -> bool {
    let mut all = true;

    // Domains: each costs 4 units of an 8-unit supply, so a third has no memory.
    let mut mem = Memory::new(8);
    let mut slots = [Domain::EMPTY, Domain::EMPTY, Domain::EMPTY];
    let mut domains = Domains::new(&mut slots);
    let parent = domains.create(None, true, &mut mem);
    let child = parent.and_then(|p| domains.create(Some(p), false, &mut mem));
    check(&mut all, "two-domains", parent.is_ok() && child.is_ok());
    check(
        &mut all,
        "third-domain-no-memory",
        domains.create(None, false, &mut mem) == Err(DomainError::Memory(MemError::NoSpace)),
    );
    let (Ok(parent), Ok(child)) = (parent, child) else {
        return false;
    };

    // Capabilities: a root, a chain and a sibling below it, then a stepped revoke of the root.
    let mut cap_slots = [Slot::EMPTY; 8];
    let Ok(mut caps) = CapTable::new(&mut cap_slots) else {
        return false;
    };
    let root = caps.insert_root(Rights::ALL);
    let mid = root.and_then(|r| caps.derive(r, Rights(0b11)));
    let leaf = mid.and_then(|m| caps.derive(m, Rights(0b01)));
    let side = mid.and_then(|m| caps.derive(m, Rights(0b10)));
    let (Ok(root), Ok(mid), Ok(leaf), Ok(side)) = (root, mid, leaf, side) else {
        return false;
    };
    check(&mut all, "derive-live", caps.live_count() == 4);
    check(
        &mut all,
        "derive-widening-refused",
        caps.derive(leaf, Rights(0b11)) == Err(CapError::Rights),
    );
    check(
        &mut all,
        "leaf-parent-is-mid",
        caps.parent(leaf) == Some(mid),
    );

    // Three descendants at one per step: two steps report More, the third Done.
    let step1 = caps.revoke_step(root, 1);
    check(
        &mut all,
        "revoke-step-1-more",
        step1 == Ok(Progress::More(1)),
    );
    check(&mut all, "revoke-marks-root", caps.is_revoking(root));
    check(
        &mut all,
        "derive-below-marked-refused",
        caps.derive(root, Rights(1)) == Err(CapError::Revoking),
    );
    let step2 = caps.revoke_step(root, 1);
    check(
        &mut all,
        "revoke-step-2-more",
        step2 == Ok(Progress::More(1)),
    );
    let step3 = caps.revoke_step(root, 1);
    check(
        &mut all,
        "revoke-step-3-done",
        step3 == Ok(Progress::Done(1)),
    );
    check(
        &mut all,
        "revoke-leaves-root-only",
        caps.live_count() == 1 && caps.is_live(root) && !caps.is_revoking(root),
    );
    check(
        &mut all,
        "revoked-refs-dead",
        !caps.is_live(mid) && !caps.is_live(leaf) && !caps.is_live(side),
    );
    check(
        &mut all,
        "revoke-bad-ref",
        caps.revoke_step(CapRef(7), 1) == Err(CapError::BadRef),
    );

    // Fault routing: the child's fault goes to its accepting parent; the parent's, with no
    // handler above it, destroys it and returns its memory to the supply.
    check(
        &mut all,
        "fault-child-routed",
        domains.fault(child, &mut mem) == Ok(Delivery::Handler(parent)),
    );
    check(
        &mut all,
        "fault-root-destroyed",
        domains.fault(parent, &mut mem) == Ok(Delivery::Destroyed),
    );
    check(
        &mut all,
        "destroy-returns-memory",
        mem.free() == 8 && !domains.is_alive(parent) && !domains.is_alive(child),
    );

    put_str(if all {
        "result: all checks passed\n"
    } else {
        "result: a check failed\n"
    });
    all
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    put_str("PANIC\n");
    guest::halt()
}

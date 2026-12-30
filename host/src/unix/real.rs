//! What Linux says about the computer (crate::real).
use std::path::Path;

/// The parts of the computer, a folder for each
const BUS: &str = "/sys/bus/pci/devices";

/// Is this program kept apart from the rest of the computer, in a container?
pub fn apart() -> Option<String> {
    // the first ones of all, which the kernel itself makes, always have these numbers (include/uapi/linux/nsfs.h). Whoever starts a container makes others
    for (n, first) in [("pid", "pid:[4026531836]"), ("cgroup", "cgroup:[4026531835]")] {
        if let Ok(l) = std::fs::read_link(format!("/proc/self/ns/{n}")) { if l != Path::new(first) { return Some(format!("container, {}", l.display())); } }
    }
    // those that share them with the computer leave a note
    ["/.dockerenv", "/run/.containerenv", "/run/systemd/container"].iter().find(|f| Path::new(f).exists()).map(|f| format!("container, {f}"))
}
/// The tests of this project run on computers of GitHub, and those are virtual. A development build starts there and on no other such machine: Azure, where they are, gives all of its machines this number.
pub fn tests() -> bool { cfg!(feature = "trace") && std::env::var_os("GITHUB_ACTIONS").is_some() && std::fs::read_to_string("/sys/class/dmi/id/chassis_asset_tag").is_ok_and(|t| t.trim() == "7783-7084-3265-9085-8269-3286-77") }
/// What does the processor say? And every PC has parts: where there are none, the kernel is a program like others. (But a computer may keep it to itself what it has)
#[cfg(target_arch = "x86_64")]
pub fn guest() -> Option<String> {
    let none = || match std::fs::read_dir(BUS) { Ok(mut l) => l.next().is_none(), Err(e) => e.kind() == std::io::ErrorKind::NotFound };
    crate::real::played(|l| { let r = std::arch::x86_64::__cpuid(l); [r.eax, r.ebx, r.ecx, r.edx] }, false).or_else(|| none().then(|| "no parts".into()))
}
/// An ARM processor tells a program neither whether somebody plays it nor about a thermometer. But over these buses only virtual machines talk to the computer. (7 is a small processor beside the big one: with
/// that real computers talk in the same way.) And parts by Amazon and Google are only in the computers that these rent out
#[cfg(target_arch = "aarch64")]
pub fn guest() -> Option<String> {
    let there = |bus: &str| std::fs::read_dir(format!("/sys/bus/{bus}/devices")).into_iter().flatten().flatten().any(|d| std::fs::read_to_string(d.path().join("device")).map_or(true, |t| t.trim() != "0x0007"));
    let rented = || parts().iter().find(|p| [0x1d0f, 0x1ae0].contains(&p[0])).map(|p| format!("virtual part, {:04x}:{:04x}", p[0], p[1]));
    ["virtio", "vmbus", "xen"].into_iter().find(|b| there(b)).map(|b| format!("virtual parts, {b}")).or_else(rented)
}
/// The parts on the bus
pub fn parts() -> Vec<[u16; 4]> {
    let two = |t: &str, k: &str| { let (a, b) = t.lines().find_map(|l| l.strip_prefix(k))?.split_once(':')?; Some([u16::from_str_radix(a, 16).ok()?, u16::from_str_radix(b, 16).ok()?]) };
    std::fs::read_dir(BUS).into_iter().flatten().flatten().filter_map(|d| {
        let t = std::fs::read_to_string(d.path().join("uevent")).ok()?;
        let ([a, b], [c, d]) = (two(&t, "PCI_ID=")?, two(&t, "PCI_SUBSYS_ID=").unwrap_or_default());
        Some([a, b, c, d])
    }).collect()
}

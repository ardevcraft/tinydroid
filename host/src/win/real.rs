//! What Windows says about the computer (crate::real).
use super::api::*;

#[link(name = "kernel32")]
extern "system" { fn FreeLibrary(m: H) -> i32; }

/// Is this program kept apart from the rest of the computer?
pub fn apart() -> Option<String> {
    // each folder of Wine has names and files of its own, so a claim holds in one of them only, and the system below has a program of its own. Our tests need it (docs/building.md), with a development build
    if !cfg!(feature = "trace") && super::wine() { return Some("Wine".into()); }
    // Windows has this number in a container, and nowhere else
    super::check::registry("SYSTEM\\CurrentControlSet\\Control", "ContainerType").filter(|t| t != "0").map(|t| format!("container, {t}"))
}
/// Is this a device of the self-check? That runs in a virtual machine, too: a release is tried on the Windows of GitHub before anybody gets it (.github/workflows/windows.yml)
pub fn tests() -> bool { super::one::child() }
/// What does the processor say?
pub fn guest() -> Option<String> {
    if !super::kind().3 { return crate::real::played(|l| { let r = std::arch::x86_64::__cpuid(l); [r.eax, r.ebx, r.ecx, r.edx] }, true); }
    // on ARM the processor that this program sees is one that Windows plays, on every computer. But Windows itself says what it runs on (SystemHypervisorDetailInformation), with the same numbers
    let (f, mut h) = (far("ntdll.dll", c"NtQuerySystemInformation"), [0u32; 28]);
    if f == 0 { return None; }
    let f: unsafe extern "system" fn(u32, *mut u32, u32, *mut u32) -> i32 = unsafe { std::mem::transmute(f) };
    (unsafe { f(0x9f, h.as_mut_ptr(), 112, std::ptr::null_mut()) } == 0 && h[4] != 0 && !crate::real::first(h[4], h[13])).then(|| "virtual machine".into())
}
/// The parts that are on the bus now. (The registry also has all that ever were there, maybe in another computer)
pub fn parts() -> Vec<[u16; 4]> {
    let mut v = vec![];
    unsafe {
        let m = LoadLibraryExW(wide("cfgmgr32.dll").as_ptr(), 0, 0x800);
        if m == 0 { return v; }
        let f = |n: &std::ffi::CStr| GetProcAddress(m, n.as_ptr() as *const u8);
        let (size, list) = (f(c"CM_Get_Device_ID_List_SizeW"), f(c"CM_Get_Device_ID_ListW"));
        if size != 0 && list != 0 {
            let size: unsafe extern "system" fn(*mut u32, *const u16, u32) -> u32 = std::mem::transmute(size);
            let list: unsafe extern "system" fn(*const u16, *mut u16, u32, u32) -> u32 = std::mem::transmute(list);
            let (mut n, bus) = (0, wide("PCI"));
            if size(&mut n, bus.as_ptr(), 0x101) == 0 {
                let mut b = vec![0u16; n as usize];
                if list(bus.as_ptr(), b.as_mut_ptr(), n, 0x101) == 0 { v = b.split(|c| *c == 0).filter_map(|s| part(&String::from_utf16_lossy(s))).collect(); }
            }
        }
        FreeLibrary(m);
    }
    v
}
/// As it calls them: PCI\VEN_8086&DEV_1904&SUBSYS_505317AA&REV_08\3&11583659&0&00
fn part(s: &str) -> Option<[u16; 4]> {
    let n = |k: &str, on: usize| { let i = s.find(k)? + k.len() + on; u16::from_str_radix(s.get(i..i + 4)?, 16).ok() };
    Some([n("VEN_", 0)?, n("DEV_", 0)?, n("SUBSYS_", 4).unwrap_or(0), n("SUBSYS_", 0).unwrap_or(0)])
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_of_parts() {
        assert_eq!(super::part("PCI\\VEN_8086&DEV_1904&SUBSYS_505317AA&REV_08\\3&11583659&0&00"), Some([0x8086, 0x1904, 0x17aa, 0x5053]));
        assert_eq!(super::part("PCI\\VEN_15AD&DEV_0740"), Some([0x15ad, 0x0740, 0, 0]));
        assert_eq!((super::part(""), super::part("PCI\\VEN_80")), (None, None));
    }
}

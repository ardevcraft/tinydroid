//! What macOS says about the computer (crate::real).

/// (macOS itself has no containers: whatever starts some on a Mac runs them in a virtual machine with Linux)
pub fn apart() -> Option<String> { None }
/// (no test starts a device on the Macs of GitHub, which are virtual)
pub fn tests() -> bool { false }
/// macOS says whether it runs in a virtual machine. An Intel processor says it as well, and more: but not where macOS plays that one, as it does for programs that are made for Intel on every Mac with Apple silicon
pub fn guest() -> Option<String> {
    let on = |n: &std::ffi::CStr| { let (mut v, mut l) = (0i32, 4); unsafe { libc::sysctlbyname(n.as_ptr(), &mut v as *mut i32 as *mut _, &mut l, std::ptr::null_mut(), 0) == 0 && v != 0 } };
    if on(c"kern.hv_vmm_present") { return Some("virtual machine".into()); }
    #[cfg(target_arch = "x86_64")]
    if !on(c"sysctl.proc_translated") { return crate::real::played(|l| { let r = std::arch::x86_64::__cpuid(l); [r.eax, r.ebx, r.ecx, r.edx] }, false); }
    None
}
/// (what has been said is enough here)
pub fn parts() -> Vec<[u16; 4]> { vec![] }

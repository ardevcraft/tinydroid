//! What macOS says about the computer (crate::real).

/// (macOS itself has no containers: whatever starts some on a Mac runs them in a virtual machine with Linux)
pub fn apart() -> Option<String> { None }
/// (no test starts a device on the Macs of GitHub, which are virtual, so nothing has to be let through there)
pub fn case(_: &[&str]) -> bool { false }
/// An Intel processor says it, and more than macOS, which some people have changed so that an old Mac still gets updates. But not where macOS plays that processor, as it does for programs that are made for
/// Intel on every Mac with Apple silicon: there macOS itself says whether it runs in a virtual machine
pub fn guest() -> Option<String> {
    let on = |n: &std::ffi::CStr| { let (mut v, mut l) = (0i32, 4); unsafe { libc::sysctlbyname(n.as_ptr(), &mut v as *mut i32 as *mut _, &mut l, std::ptr::null_mut(), 0) == 0 && v != 0 } };
    #[cfg(target_arch = "x86_64")]
    if !on(c"sysctl.proc_translated") { return crate::real::played(|l| { let r = std::arch::x86_64::__cpuid(l); [r.eax, r.ebx, r.ecx, r.edx] }, false); }
    on(c"kern.hv_vmm_present").then(|| "virtual machine".into())
}
/// (what has been said is enough here)
pub fn parts() -> Vec<[u16; 4]> { vec![] }

pub fn sys_system_suspend_enter(
    resource: HandleValue,
    resume_deadline: zx_instant_boot_t,
    options: u64,
    out_header: UserOutPtr<zx_wake_source_report_header_t>,
    out_entries: UserOutPtr<zx_wake_source_report_entry_t>,
    num_entries: u32,
    actual_entries: UserOutPtr<u32>,
) -> Result<(), Status> {
    validate_system_resource(resource, ZX_RSRC_SYSTEM_INFO_BASE)?;

    // SAFETY: Syscalls execute in normal userspace-backed thread context after
    // `LK_INIT_LEVEL_PLATFORM` has completed, with no spinlocks, `HotplugLock`, `TransitionLock`,
    // or active `ChainLockTransaction` held.
    unsafe {
        suspend_enter(
            resume_deadline,
            options,
            out_header,
            out_entries,
            num_entries,
            actual_entries,
        )
    }
}

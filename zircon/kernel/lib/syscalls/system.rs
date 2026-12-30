pub fn sys_system_get_performance_info(
    resource: HandleValue,
    topic: u32,
    info_count: usize,
    info_void: UserOutPtr<u8>,
    output_count: UserOutPtr<usize>,
) -> Result<(), Status> {
    validate_system_resource(resource, ZX_RSRC_SYSTEM_INFO_BASE)?;

    let num_cpus = PerCpu::processor_count();
    if info_count != num_cpus {
        return Err(Status::OUT_OF_RANGE);
    }
    if output_count.is_null() {
        return Err(Status::INVALID_ARGS);
    }

    match topic {
        ZX_CPU_PERF_SCALE => {
            let mut info =
                kalloc::Box::<[zx_cpu_performance_info_t]>::try_new_zeroed_init_slice(info_count)
                    .map_err(|_| Status::NO_MEMORY)?;
            // SAFETY: `info.len() == info_count == num_cpus` and no scheduler queue lock is held
            // on the syscall entry path.
            unsafe { Scheduler::get_performance_scales(&mut info) };
            info_void.reinterpret::<zx_cpu_performance_info_t>().copy_slice_to_user(&info)?;
            output_count.write(info_count)?;
            Ok(())
        }
        ZX_CPU_DEFAULT_PERF_SCALE => {
            let mut info =
                kalloc::Box::<[zx_cpu_performance_info_t]>::try_new_zeroed_init_slice(info_count)
                    .map_err(|_| Status::NO_MEMORY)?;
            // SAFETY: `info.len() == info_count == num_cpus` and no scheduler queue lock is held
            // on the syscall entry path.
            unsafe { Scheduler::get_default_performance_scales(&mut info) };
            info_void.reinterpret::<zx_cpu_performance_info_t>().copy_slice_to_user(&info)?;
            output_count.write(info_count)?;
            Ok(())
        }
        ZX_CPU_PERF_LIMIT => {
            let mut info =
                kalloc::Box::<[zx_cpu_perf_limit_t]>::try_new_zeroed_init_slice(info_count)
                    .map_err(|_| Status::NO_MEMORY)?;
            // SAFETY: `info.len() == info_count == num_cpus` and no scheduler queue lock is held
            // on the syscall entry path.
            unsafe { Scheduler::get_processing_limits(&mut info) };
            info_void.reinterpret::<zx_cpu_perf_limit_t>().copy_slice_to_user(&info)?;
            output_count.write(info_count)?;
            Ok(())
        }
        _ => Err(Status::INVALID_ARGS),
    }
}

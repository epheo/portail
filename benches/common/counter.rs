//! A thread's user-space instruction count, read from the PMU.

use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

/// `perf_event_attr` up to `PERF_ATTR_SIZE_VER0`, which every kernel since
/// 2.6.31 accepts; the fields past it stay zero.
#[repr(C)]
#[derive(Default)]
struct PerfEventAttr {
    kind: u32,
    size: u32,
    config: u64,
    sample_period: u64,
    sample_type: u64,
    read_format: u64,
    flags: u64,
    wakeup_events: u32,
    bp_type: u32,
    config1: u64,
}

const PERF_TYPE_HARDWARE: u32 = 0;
const PERF_COUNT_HW_INSTRUCTIONS: u64 = 1;
const PERF_FORMAT_TOTAL_TIME_ENABLED: u64 = 1;
const PERF_FORMAT_TOTAL_TIME_RUNNING: u64 = 2;
/// Threads it starts later count too.
const INHERIT: u64 = 1 << 1;
// perf_event_paranoid 2 admits counting one's own threads only with both.
const EXCLUDE_KERNEL: u64 = 1 << 5;
const EXCLUDE_HV: u64 = 1 << 6;
const PERF_FLAG_FD_CLOEXEC: libc::c_ulong = 1 << 3;

pub struct Counter {
    fd: OwnedFd,
}

impl Counter {
    /// Counts the thread `tid` and those it starts, 0 the calling thread
    /// alone. Panics where the PMU cannot be read (no counters in a VM,
    /// perf_event_paranoid above 2): a gate must not fall back silently.
    pub fn open(tid: libc::pid_t) -> Self {
        let inherit = if tid == 0 { 0 } else { INHERIT };
        let attr = PerfEventAttr {
            kind: PERF_TYPE_HARDWARE,
            size: std::mem::size_of::<PerfEventAttr>() as u32,
            config: PERF_COUNT_HW_INSTRUCTIONS,
            read_format: PERF_FORMAT_TOTAL_TIME_ENABLED | PERF_FORMAT_TOTAL_TIME_RUNNING,
            flags: EXCLUDE_KERNEL | EXCLUDE_HV | inherit,
            ..PerfEventAttr::default()
        };
        // SAFETY: attr outlives the call; cpu -1 counts the thread on any
        // CPU, group -1 opens a lone counter.
        let fd = unsafe {
            libc::syscall(
                libc::SYS_perf_event_open,
                &attr as *const PerfEventAttr,
                tid,
                -1 as libc::c_int,
                -1 as libc::c_int,
                PERF_FLAG_FD_CLOEXEC,
            )
        };
        if fd < 0 {
            panic!(
                "perf_event_open(instructions) failed: {}; \
                 counting instructions needs a readable PMU",
                std::io::Error::last_os_error()
            );
        }
        // SAFETY: the kernel just returned this fd, owned by nothing else.
        let fd = unsafe { OwnedFd::from_raw_fd(fd as libc::c_int) };
        Self { fd }
    }

    pub fn read(&self) -> u64 {
        let mut values = [0u64; 3];
        // SAFETY: values is 24 writable bytes, the size read_format asks for.
        let n = unsafe {
            libc::read(
                self.fd.as_raw_fd(),
                values.as_mut_ptr().cast(),
                std::mem::size_of_val(&values),
            )
        };
        assert_eq!(
            n,
            24,
            "perf counter read: {}",
            std::io::Error::last_os_error()
        );
        let [count, enabled, running] = values;
        // A multiplexed counter reports a scaled estimate, not a count.
        assert_eq!(
            enabled, running,
            "instruction counter was multiplexed: another perf user shares the PMU"
        );
        count
    }
}

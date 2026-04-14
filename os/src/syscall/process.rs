//! Process management syscalls
use crate::config::PAGE_SIZE;
use crate::mm::{MapPermission, PageTable, PTEFlags, VirtAddr};
use crate::task::{
    change_program_brk, current_syscall_count, current_user_token, exit_current_and_run_next,
    mmap_current, munmap_current, suspend_current_and_run_next,
};
use crate::timer::get_time_us;
use core::mem::size_of;

#[repr(C)]
#[derive(Debug)]
pub struct TimeVal {
    pub sec: usize,
    pub usec: usize,
}

fn copy_from_user(token: usize, src: usize, dst: &mut [u8]) -> Result<(), ()> {
    let page_table = PageTable::from_token(token);
    let mut copied = 0usize;
    while copied < dst.len() {
        let cur_va = VirtAddr::from(src + copied);
        let vpn = cur_va.floor();
        let pte = page_table.translate(vpn).ok_or(())?;
        if !pte.is_valid() {
            return Err(());
        }
        let flags = pte.flags();
        if !flags.contains(PTEFlags::U) || !flags.contains(PTEFlags::R) {
            return Err(());
        }
        let ppn = pte.ppn();
        let page_off = cur_va.page_offset();
        let n = (PAGE_SIZE - page_off).min(dst.len() - copied);
        let src_bytes = &ppn.get_bytes_array()[page_off..page_off + n];
        dst[copied..copied + n].copy_from_slice(src_bytes);
        copied += n;
    }
    Ok(())
}

fn copy_to_user(token: usize, dst: usize, src: &[u8]) -> Result<(), ()> {
    let page_table = PageTable::from_token(token);
    let mut copied = 0usize;
    while copied < src.len() {
        let cur_va = VirtAddr::from(dst + copied);
        let vpn = cur_va.floor();
        let pte = page_table.translate(vpn).ok_or(())?;
        if !pte.is_valid() {
            return Err(());
        }
        let flags = pte.flags();
        if !flags.contains(PTEFlags::U) || !flags.contains(PTEFlags::W) {
            return Err(());
        }
        let ppn = pte.ppn();
        let page_off = cur_va.page_offset();
        let n = (PAGE_SIZE - page_off).min(src.len() - copied);
        let dst_bytes = &mut ppn.get_bytes_array()[page_off..page_off + n];
        dst_bytes.copy_from_slice(&src[copied..copied + n]);
        copied += n;
    }
    Ok(())
}

/// task exits and submit an exit code
pub fn sys_exit(_exit_code: i32) -> ! {
    trace!("kernel: sys_exit");
    exit_current_and_run_next();
    panic!("Unreachable in sys_exit!");
}

/// current task gives up resources for other tasks
pub fn sys_yield() -> isize {
    trace!("kernel: sys_yield");
    suspend_current_and_run_next();
    0
}

/// YOUR JOB: get time with second and microsecond
/// HINT: You might reimplement it with virtual memory management.
/// HINT: What if [`TimeVal`] is splitted by two pages ?
pub fn sys_get_time(ts: *mut TimeVal, _tz: usize) -> isize {
    trace!("kernel: sys_get_time");
    if ts.is_null() {
        return -1;
    }
    let us = get_time_us();
    let tv = TimeVal {
        sec: us / 1_000_000,
        usec: us % 1_000_000,
    };
    let src = unsafe {
        core::slice::from_raw_parts((&tv as *const TimeVal) as *const u8, size_of::<TimeVal>())
    };
    if copy_to_user(current_user_token(), ts as usize, src).is_err() {
        return -1;
    }
    0
}

/// TODO: Finish sys_trace to pass testcases
/// HINT: You might reimplement it with virtual memory management.
pub fn sys_trace(trace_request: usize, id: usize, data: usize) -> isize {
    trace!("kernel: sys_trace");
    let token = current_user_token();
    match trace_request {
        0 => {
            let mut byte = [0u8; 1];
            if copy_from_user(token, id, &mut byte).is_err() {
                return -1;
            }
            byte[0] as isize
        }
        1 => {
            let byte = [data as u8];
            if copy_to_user(token, id, &byte).is_err() {
                return -1;
            }
            0
        }
        2 => current_syscall_count(id) as isize,
        _ => -1,
    }
}

// YOUR JOB: Implement mmap.
pub fn sys_mmap(start: usize, len: usize, prot: usize) -> isize {
    trace!("kernel: sys_mmap");
    if start % PAGE_SIZE != 0 {
        return -1;
    }
    if prot & !0x7 != 0 {
        return -1;
    }
    if prot & 0x7 == 0 {
        return -1;
    }
    let len = if len == 0 {
        0
    } else {
        match len.checked_add(PAGE_SIZE - 1) {
            Some(v) => v & !(PAGE_SIZE - 1),
            None => return -1,
        }
    };
    let mut perm = MapPermission::U;
    if prot & 0x1 != 0 {
        perm |= MapPermission::R;
    }
    if prot & 0x2 != 0 {
        perm |= MapPermission::W;
    }
    if prot & 0x4 != 0 {
        perm |= MapPermission::X;
    }
    if mmap_current(start, len, perm).is_err() {
        return -1;
    }
    0
}

// YOUR JOB: Implement munmap.
pub fn sys_munmap(start: usize, len: usize) -> isize {
    trace!("kernel: sys_munmap");
    if start % PAGE_SIZE != 0 {
        return -1;
    }
    let len = if len == 0 {
        0
    } else {
        match len.checked_add(PAGE_SIZE - 1) {
            Some(v) => v & !(PAGE_SIZE - 1),
            None => return -1,
        }
    };
    if munmap_current(start, len).is_err() {
        return -1;
    }
    0
}
/// change data segment size
pub fn sys_sbrk(size: i32) -> isize {
    trace!("kernel: sys_sbrk");
    if let Some(old_brk) = change_program_brk(size) {
        old_brk as isize
    } else {
        -1
    }
}

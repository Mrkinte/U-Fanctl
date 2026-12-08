#![allow(unsafe_code)]

use std::ffi::CString;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

const NVME_IOCTL_ADMIN_CMD: libc::c_ulong = 0xC048_4E41;
const GET_LOG_PAGE: u8 = 0x02;
const SMART_LOG_ID: u32 = 0x02;
const ALL_NAMESPACES: u32 = 0xFFFF_FFFF;
const LOG_BUFFER_LEN: u32 = 512;

#[repr(C)]
#[derive(Default)]
struct NvmeAdminCmd {
    opcode: u8,
    flags: u8,
    rsvd1: u16,
    nsid: u32,
    cdw2: u32,
    cdw3: u32,
    metadata: u64,
    addr: u64,
    metadata_len: u32,
    data_len: u32,
    cdw10: u32,
    cdw11: u32,
    cdw12: u32,
    cdw13: u32,
    cdw14: u32,
    cdw15: u32,
    timeout_ms: u32,
    rsvd2: u32,
}

pub fn is_nvme(name: &str) -> bool {
    name.starts_with("nvme")
}

pub fn read_temperature(block_name: &str) -> Option<f64> {
    let controller = controller_name(block_name)?;
    let fd = open_device(&format!("/dev/{controller}"))?;

    let mut buffer = [0u8; LOG_BUFFER_LEN as usize];
    let mut command = NvmeAdminCmd {
        opcode: GET_LOG_PAGE,
        nsid: ALL_NAMESPACES,
        addr: buffer.as_mut_ptr() as u64,
        data_len: LOG_BUFFER_LEN,
        // NUMD 是日志页 DWORD 数减一，温度位于 SMART/Health 日志页偏移 1-2
        cdw10: SMART_LOG_ID | ((LOG_BUFFER_LEN / 4 - 1) << 16),
        ..Default::default()
    };

    // SAFETY: 命令结构与内核 nvme_admin_cmd 布局一致，缓冲区和指针在调用期间有效
    let result = unsafe { libc::ioctl(fd.as_raw_fd(), NVME_IOCTL_ADMIN_CMD as _, &mut command) };

    if result < 0 {
        return None;
    }

    parse_temperature(&buffer)
}

pub fn parse_temperature(buffer: &[u8]) -> Option<f64> {
    if buffer.len() < 3 {
        return None;
    }

    let kelvin = u16::from_le_bytes([buffer[1], buffer[2]]);

    if kelvin < 273 {
        return None;
    }

    let celsius = f64::from(kelvin) - 273.0;

    if (0.0..=150.0).contains(&celsius) {
        Some(celsius)
    } else {
        None
    }
}

fn controller_name(block_name: &str) -> Option<String> {
    if !block_name.starts_with("nvme") {
        return None;
    }

    let rest = &block_name[4..];
    let index: String = rest.chars().take_while(|ch| ch.is_ascii_digit()).collect();

    if index.is_empty() {
        None
    } else {
        Some(format!("nvme{index}"))
    }
}

fn open_device(path: &str) -> Option<OwnedFd> {
    let path = CString::new(path).ok()?;

    // SAFETY: path 是合法的以 NUL 结尾的 C 字符串
    let fd = unsafe { libc::open(path.as_ptr(), libc::O_RDONLY) };

    if fd < 0 {
        None
    } else {
        // SAFETY: fd 由 open 返回且有效
        Some(unsafe { OwnedFd::from_raw_fd(fd) })
    }
}

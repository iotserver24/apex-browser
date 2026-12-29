/// Zero-dependency process-tree memory reader.
/// Avoids pulling `sysinfo` buffers into RAM — uses tiny direct `/proc` reads on Linux!
#[derive(Debug, Clone, Default)]
pub struct MemoryStats {
    pub total_pss_mb: u64,
    pub process_count: u32,
}

#[cfg(target_os = "linux")]
pub fn read_memory_stats() -> MemoryStats {
    use std::collections::{HashSet, VecDeque};
    let root = std::process::id();
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    visited.insert(root);
    queue.push_back(root);

    let mut total_kb: u64 = 0;
    let mut count: u32 = 0;

    while let Some(pid) = queue.pop_front() {
        total_kb = total_kb.saturating_add(read_pid_pss_kb(pid));
        count = count.saturating_add(1);

        let children_path = format!("/proc/{}/task/{}/children", pid, pid);
        if let Ok(raw) = std::fs::read_to_string(&children_path) {
            for tok in raw.split_whitespace() {
                if let Ok(child) = tok.parse::<u32>() {
                    if visited.insert(child) {
                        queue.push_back(child);
                    }
                }
            }
        }
    }

    MemoryStats {
        total_pss_mb: total_kb / 1024,
        process_count: count.max(1),
    }
}

#[cfg(target_os = "linux")]
fn read_pid_pss_kb(pid: u32) -> u64 {
    if let Ok(rollup) = std::fs::read_to_string(format!("/proc/{}/smaps_rollup", pid)) {
        for line in rollup.lines() {
            if let Some(rest) = line.strip_prefix("Pss:") {
                if let Some(kb) = rest.split_whitespace().next().and_then(|s| s.parse::<u64>().ok()) {
                    return kb;
                }
            }
        }
    }
    if let Ok(status) = std::fs::read_to_string(format!("/proc/{}/status", pid)) {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                if let Some(kb) = rest.split_whitespace().next().and_then(|s| s.parse::<u64>().ok()) {
                    return kb;
                }
            }
        }
    }
    0
}

#[cfg(not(target_os = "linux"))]
pub fn read_memory_stats() -> MemoryStats {
    MemoryStats {
        total_pss_mb: 0,
        process_count: 1,
    }
}

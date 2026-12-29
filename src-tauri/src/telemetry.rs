use crate::models::{now_secs, ProcessMemoryEntry, TelemetrySnapshot};
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Instant;
use sysinfo::{Networks, Pid, ProcessRefreshKind, ProcessesToUpdate, System};

pub struct TelemetryCollector {
    system: System,
    networks: Networks,
    current_pid: Option<Pid>,
    tracked_pids: Vec<Pid>,
    last_tree_scan_at: Option<Instant>,
    last_pss_at: Option<Instant>,
    cached_pss_bytes: HashMap<u32, u64>,
    last_sample_at: Instant,
    last_snapshot: TelemetrySnapshot,
}

impl TelemetryCollector {
    pub fn new() -> Self {
        let mut system = System::new();
        system.refresh_memory();
        system.refresh_cpu_usage();
        let networks = Networks::new_with_refreshed_list();
        let current_pid = sysinfo::get_current_pid().ok();

        let last_snapshot = TelemetrySnapshot {
            timestamp: now_secs(),
            system_cpu_pct: 0.0,
            system_ram_used_mb: system.used_memory() / (1024 * 1024),
            system_ram_total_mb: system.total_memory() / (1024 * 1024),
            apex_ram_mb: 0,
            apex_cpu_pct: 0.0,
            apex_process_count: 1,
            processes: Vec::new(),
            net_rx_kbps: 0.0,
            net_tx_kbps: 0.0,
            estimated_chromium_mb: 360,
            live_tab_count: 0,
            sleeping_tab_count: 0,
            ads_blocked_total: 0,
            ram_limit_triggered: false,
        };

        Self {
            system,
            networks,
            current_pid,
            tracked_pids: current_pid.into_iter().collect(),
            last_tree_scan_at: None,
            last_pss_at: None,
            cached_pss_bytes: HashMap::new(),
            last_sample_at: Instant::now(),
            last_snapshot,
        }
    }

    pub fn last(&self) -> TelemetrySnapshot {
        self.last_snapshot.clone()
    }

    pub fn sample(
        &mut self,
        live_tab_count: u32,
        sleeping_tab_count: u32,
        ads_blocked_total: u64,
        ram_limit_triggered: bool,
    ) -> TelemetrySnapshot {
        let elapsed = self.last_sample_at.elapsed().as_secs_f64().max(0.25);
        self.last_sample_at = Instant::now();

        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.networks.refresh(true);

        // Re-discover child PIDs cheaply every 10s (or on first tick) — NEVER scans all OS processes every tick!
        let should_rescan = self
            .last_tree_scan_at
            .map(|t| t.elapsed().as_secs() >= 10)
            .unwrap_or(true);
        if should_rescan {
            self.refresh_tracked_pids();
            self.last_tree_scan_at = Some(Instant::now());
        }

        // Refresh ONLY Apex's own tiny list of PIDs (~3 processes instead of ~500).
        if !self.tracked_pids.is_empty() {
            self.system.refresh_processes_specifics(
                ProcessesToUpdate::Some(&self.tracked_pids),
                true,
                ProcessRefreshKind::nothing().with_memory().with_cpu(),
            );
        }

        // Read expensive kernel smaps_rollup PSS at most every 8s (fast VmRSS cache between refreshes).
        let refresh_pss = self
            .last_pss_at
            .map(|t| t.elapsed().as_secs() >= 8)
            .unwrap_or(true);
        if refresh_pss {
            self.last_pss_at = Some(Instant::now());
        }

        let mut rx_bytes: u64 = 0;
        let mut tx_bytes: u64 = 0;
        for (_name, data) in &self.networks {
            rx_bytes = rx_bytes.saturating_add(data.received());
            tx_bytes = tx_bytes.saturating_add(data.transmitted());
        }

        let total_mem_bytes = self.system.total_memory().max(1);
        let mut total_bytes: u64 = 0;
        let mut total_cpu: f32 = 0.0;
        let mut processes: Vec<ProcessMemoryEntry> = Vec::with_capacity(self.tracked_pids.len());
        let mut alive_pids: Vec<Pid> = Vec::with_capacity(self.tracked_pids.len());

        for &pid in &self.tracked_pids {
            let Some(proc_info) = self.system.process(pid) else {
                self.cached_pss_bytes.remove(&pid.as_u32());
                continue;
            };
            if proc_info.thread_kind().is_some() {
                continue;
            }
            alive_pids.push(pid);
            let pid_u32 = pid.as_u32();
            let mem_bytes = if refresh_pss || !self.cached_pss_bytes.contains_key(&pid_u32) {
                let measured = read_accurate_process_bytes(pid_u32, proc_info.memory());
                self.cached_pss_bytes.insert(pid_u32, measured);
                measured
            } else {
                *self.cached_pss_bytes.get(&pid_u32).unwrap_or(&proc_info.memory())
            };
            let clamped = mem_bytes.min(total_mem_bytes);
            let cpu = proc_info.cpu_usage();
            let cores = self.system.cpus().len().max(1) as f32;
            total_bytes = total_bytes.saturating_add(clamped);
            total_cpu += cpu;

            processes.push(ProcessMemoryEntry {
                pid: pid_u32,
                name: clean_proc_name(&proc_info.name().to_string_lossy()),
                ram_mb: clamped / (1024 * 1024),
                cpu_pct: ((cpu / cores) * 10.0).round() / 10.0,
            });
        }

        self.tracked_pids = alive_pids;
        processes.sort_by(|a, b| b.ram_mb.cmp(&a.ram_mb));

        let apex_ram_mb = total_bytes / (1024 * 1024);
        // Normalize summed per-process CPU usage by logical CPU core count so it matches OS top-bar %.
        let cores = self.system.cpus().len().max(1) as f32;
        let normalized_cpu = ((total_cpu / cores) * 10.0).round() / 10.0;
        let total_tabs = live_tab_count.saturating_add(sleeping_tab_count) as u64;
        let estimated_chromium_mb = 360 + total_tabs.saturating_mul(165);

        let snapshot = TelemetrySnapshot {
            timestamp: now_secs(),
            system_cpu_pct: (self.system.global_cpu_usage() * 10.0).round() / 10.0,
            system_ram_used_mb: self.system.used_memory() / (1024 * 1024),
            system_ram_total_mb: self.system.total_memory() / (1024 * 1024),
            apex_ram_mb,
            apex_cpu_pct: normalized_cpu.min(100.0),
            apex_process_count: processes.len().max(1) as u32,
            processes,
            net_rx_kbps: ((rx_bytes as f64 / 1024.0) / elapsed * 10.0).round() / 10.0,
            net_tx_kbps: ((tx_bytes as f64 / 1024.0) / elapsed * 10.0).round() / 10.0,
            estimated_chromium_mb,
            live_tab_count,
            sleeping_tab_count,
            ads_blocked_total,
            ram_limit_triggered,
        };

        self.last_snapshot = snapshot.clone();
        snapshot
    }

    /// Finds Apex's direct descendant PIDs.
    /// On Linux uses O(1) `/proc/<pid>/task/<pid>/children` (no full OS process scan!).
    fn refresh_tracked_pids(&mut self) {
        let Some(root_pid) = self.current_pid else {
            return;
        };

        #[cfg(target_os = "linux")]
        {
            if let Some(found) = collect_linux_children(root_pid.as_u32()) {
                self.tracked_pids = found.into_iter().map(Pid::from_u32).collect();
                return;
            }
        }

        // Fallback for non-Linux (or kernels without CONFIG_PROC_CHILDREN).
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing(),
        );
        let procs = self.system.processes();
        let mut children: HashMap<Pid, Vec<Pid>> = HashMap::new();
        for (&pid, p) in procs {
            if p.thread_kind().is_some() {
                continue;
            }
            if let Some(parent) = p.parent() {
                if parent != pid {
                    children.entry(parent).or_default().push(pid);
                }
            }
        }
        let mut visited: HashSet<Pid> = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back(root_pid);
        visited.insert(root_pid);
        let mut result = Vec::new();
        while let Some(pid) = queue.pop_front() {
            result.push(pid);
            if let Some(kids) = children.get(&pid) {
                for &kid in kids {
                    if visited.insert(kid) {
                        queue.push_back(kid);
                    }
                }
            }
        }
        self.tracked_pids = result;
    }
}

fn clean_proc_name(raw: &str) -> String {
    if raw.contains("WebKitWeb") {
        "WebKitWebProcess".to_string()
    } else if raw.contains("WebKitNetwork") {
        "WebKitNetworkProcess".to_string()
    } else if raw.contains("WebKitGPU") {
        "WebKitGPUProcess".to_string()
    } else {
        raw.to_string()
    }
}

#[cfg(target_os = "linux")]
fn collect_linux_children(root: u32) -> Option<Vec<u32>> {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    let mut out = Vec::new();
    visited.insert(root);
    queue.push_back(root);

    while let Some(pid) = queue.pop_front() {
        out.push(pid);
        let path = format!("/proc/{}/task/{}/children", pid, pid);
        let Ok(raw) = std::fs::read_to_string(&path) else {
            if pid == root {
                return None; // kernel doesn't expose children file; use fallback
            }
            continue;
        };
        for tok in raw.split_whitespace() {
            if let Ok(child) = tok.parse::<u32>() {
                if visited.insert(child) {
                    queue.push_back(child);
                }
            }
        }
    }
    Some(out)
}

#[cfg(target_os = "linux")]
fn read_accurate_process_bytes(pid: u32, fallback_bytes: u64) -> u64 {
    if let Ok(rollup) = std::fs::read_to_string(format!("/proc/{}/smaps_rollup", pid)) {
        for line in rollup.lines() {
            if let Some(rest) = line.strip_prefix("Pss:") {
                if let Some(kb_str) = rest.split_whitespace().next() {
                    if let Ok(kb) = kb_str.parse::<u64>() {
                        return kb.saturating_mul(1024);
                    }
                }
            }
        }
    }
    if let Ok(status) = std::fs::read_to_string(format!("/proc/{}/status", pid)) {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                if let Some(kb_str) = rest.split_whitespace().next() {
                    if let Ok(kb) = kb_str.parse::<u64>() {
                        return kb.saturating_mul(1024);
                    }
                }
            }
        }
    }
    fallback_bytes
}

#[cfg(not(target_os = "linux"))]
fn read_accurate_process_bytes(_pid: u32, fallback_bytes: u64) -> u64 {
    fallback_bytes
}

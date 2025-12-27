use sysinfo::{System, Disks, Networks, CpuRefreshKind, RefreshKind};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct MemoryInfo {
    pub total: u64,      // MB
    pub used: u64,       // MB
    pub available: u64,  // MB
    pub percent: f64,
}

#[derive(Debug, Clone)]
pub struct SwapInfo {
    pub total: u64,   // MB
    pub used: u64,    // MB
    pub free: u64,    // MB
    pub percent: f64,
}

#[derive(Debug, Clone)]
pub struct CpuInfo {
    pub usage: f32,
    pub cores: usize,
    pub physical_cores: usize,
}

#[derive(Debug, Clone)]
pub struct DiskInfo {
    pub total: u64,   // GB
    pub used: u64,    // GB
    pub free: u64,    // GB
    pub percent: f64,
}

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub memory_mb: u64,
    pub memory_percent: f32,
}

#[derive(Debug, Clone)]
pub struct NetworkIO {
    pub bytes_sent: u64,    // MB
    pub bytes_recv: u64,    // MB
    pub packets_sent: u64,
    pub packets_recv: u64,
}

#[derive(Debug, Clone)]
pub struct UptimeInfo {
    pub seconds: u64,
    pub days: u64,
    pub hours: u64,
    pub minutes: u64,
    pub formatted: String,
}

#[derive(Debug, Clone)]
pub struct CpuFrequency {
    pub current: u64,
    pub min: u64,
    pub max: u64,
}

pub struct SystemMonitorData {
    sys: System,
    disks: Disks,
    networks: Networks,
}

impl SystemMonitorData {
    pub fn new() -> Self {
        let sys = System::new_with_specifics(
            RefreshKind::new()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(sysinfo::MemoryRefreshKind::everything())
                .with_processes(sysinfo::ProcessRefreshKind::everything())
        );
        let disks = Disks::new_with_refreshed_list();
        let networks = Networks::new_with_refreshed_list();
        
        Self { sys, disks, networks }
    }
    
    pub fn refresh(&mut self) {
        self.sys.refresh_all();
        self.disks.refresh();
        self.networks.refresh();
    }
    
    pub fn get_memory_info(&self) -> MemoryInfo {
        let total = self.sys.total_memory() / (1024 * 1024);  // Convert to MB
        let available = self.sys.available_memory() / (1024 * 1024);
        let used = total - available;
        let percent = if total > 0 {
            (used as f64 / total as f64) * 100.0
        } else {
            0.0
        };
        
        MemoryInfo {
            total,
            used,
            available,
            percent,
        }
    }
    
    pub fn get_swap_info(&self) -> SwapInfo {
        let total = self.sys.total_swap() / (1024 * 1024);  // Convert to MB
        let used = self.sys.used_swap() / (1024 * 1024);
        let free = total - used;
        let percent = if total > 0 {
            (used as f64 / total as f64) * 100.0
        } else {
            0.0
        };
        
        SwapInfo {
            total,
            used,
            free,
            percent,
        }
    }
    
    pub fn get_cpu_info(&mut self) -> CpuInfo {
        self.sys.refresh_cpu_usage();
        std::thread::sleep(Duration::from_millis(200));
        self.sys.refresh_cpu_usage();
        
        let usage = self.sys.global_cpu_usage();
        let cores = self.sys.cpus().len();
        let physical_cores = self.sys.physical_core_count().unwrap_or(cores);
        
        CpuInfo {
            usage,
            cores,
            physical_cores,
        }
    }
    
    pub fn get_disk_info(&self) -> DiskInfo {
        // Get root partition
        let disk = self.disks.iter()
            .find(|d| d.mount_point().to_str() == Some("/"))
            .or_else(|| self.disks.iter().next());
        
        if let Some(disk) = disk {
            let total = disk.total_space() / (1024 * 1024 * 1024);  // GB
            let available = disk.available_space() / (1024 * 1024 * 1024);
            let used = total - available;
            let percent = if total > 0 {
                (used as f64 / total as f64) * 100.0
            } else {
                0.0
            };
            
            DiskInfo {
                total,
                used,
                free: available,
                percent,
            }
        } else {
            DiskInfo {
                total: 0,
                used: 0,
                free: 0,
                percent: 0.0,
            }
        }
    }
    
    pub fn get_top_processes_by_memory(&self, limit: usize) -> Vec<ProcessInfo> {
        let mut processes: Vec<ProcessInfo> = self.sys.processes()
            .iter()
            .map(|(pid, process)| {
                ProcessInfo {
                    pid: pid.as_u32(),
                    name: process.name().to_string_lossy().to_string(),
                    memory_mb: process.memory() / (1024 * 1024),
                    memory_percent: process.memory() as f32 / self.sys.total_memory() as f32 * 100.0,
                }
            })
            .collect();
        
        // Sort by memory usage (descending)
        processes.sort_by(|a, b| b.memory_mb.cmp(&a.memory_mb));
        
        // Return top N
        processes.truncate(limit);
        processes
    }
    
    pub fn get_network_io(&self) -> NetworkIO {
        let mut bytes_sent = 0;
        let mut bytes_recv = 0;
        let mut packets_sent = 0;
        let mut packets_recv = 0;
        
        for (_interface_name, network) in self.networks.iter() {
            bytes_sent += network.total_transmitted();
            bytes_recv += network.total_received();
            packets_sent += network.total_packets_transmitted();
            packets_recv += network.total_packets_received();
        }
        
        NetworkIO {
            bytes_sent: bytes_sent / (1024 * 1024),  // MB
            bytes_recv: bytes_recv / (1024 * 1024),  // MB
            packets_sent,
            packets_recv,
        }
    }
    
    pub fn get_system_uptime(&self) -> UptimeInfo {
        let uptime_seconds = System::uptime();
        let days = uptime_seconds / 86400;
        let hours = (uptime_seconds % 86400) / 3600;
        let minutes = (uptime_seconds % 3600) / 60;
        
        UptimeInfo {
            seconds: uptime_seconds,
            days,
            hours,
            minutes,
            formatted: format!("{}d {}h {}m", days, hours, minutes),
        }
    }
    
    pub fn get_cpu_frequency(&self) -> CpuFrequency {
        let cpu = self.sys.cpus().first();
        
        if let Some(cpu) = cpu {
            CpuFrequency {
                current: cpu.frequency(),
                min: 0,  // sysinfo doesn't provide min/max easily
                max: 0,
            }
        } else {
            CpuFrequency {
                current: 0,
                min: 0,
                max: 0,
            }
        }
    }
    
    pub fn get_process_count(&self) -> usize {
        self.sys.processes().len()
    }
}

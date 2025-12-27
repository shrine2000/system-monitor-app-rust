mod system_info;

use gtk4::prelude::*;
use gtk4::{glib, Application, ApplicationWindow, Box, Label, ProgressBar, ScrolledWindow, PolicyType, Orientation, Align};
use std::cell::RefCell;
use std::rc::Rc;
use system_info::*;

const APP_ID: &str = "com.local.SystemMonitor";

const CSS_STYLE: &str = r#"
window {
    background-color: #1e1e1e;
    color: #e0e0e0;
}
.stat-card {
    background-color: #2d2d2d;
    border-radius: 8px;
    padding: 12px;
    margin: 4px;
}
.header-label {
    font-size: 18px;
    font-weight: bold;
    color: #4fc3f7;
}
.info-label {
    font-size: 13px;
    color: #b0b0b0;
}
.value-label {
    font-size: 14px;
    font-weight: 600;
    color: #ffffff;
}
progressbar {
    min-height: 8px;
}
progressbar progress {
    background-color: #4fc3f7;
    border-radius: 4px;
}
progressbar trough {
    background-color: #3a3a3a;
    border-radius: 4px;
}
.process-row {
    font-family: monospace;
    font-size: 12px;
    padding: 4px;
}
"#;

struct SystemMonitorApp {
    // Header widgets
    uptime_label: Label,
    process_count_label: Label,
    
    // CPU widgets
    cpu_info_label: Label,
    cpu_freq_label: Label,
    cpu_progress: ProgressBar,
    
    // Memory widgets
    mem_info_label: Label,
    mem_progress: ProgressBar,
    
    // Swap widgets
    swap_info_label: Label,
    swap_progress: ProgressBar,
    
    // Disk widgets
    disk_info_label: Label,
    disk_progress: ProgressBar,
    
    // Network widgets
    net_sent_label: Label,
    net_recv_label: Label,
    net_speed_label: Label,
    
    // Process list
    process_list_box: Box,
    
    // System data
    system_data: Rc<RefCell<SystemMonitorData>>,
    net_prev: Rc<RefCell<Option<NetworkIO>>>,
}

impl SystemMonitorApp {
    fn new() -> Self {
        Self {
            uptime_label: Label::new(None),
            process_count_label: Label::new(None),
            cpu_info_label: Label::new(None),
            cpu_freq_label: Label::new(None),
            cpu_progress: ProgressBar::new(),
            mem_info_label: Label::new(None),
            mem_progress: ProgressBar::new(),
            swap_info_label: Label::new(None),
            swap_progress: ProgressBar::new(),
            disk_info_label: Label::new(None),
            disk_progress: ProgressBar::new(),
            net_sent_label: Label::new(None),
            net_recv_label: Label::new(None),
            net_speed_label: Label::new(None),
            process_list_box: Box::new(Orientation::Vertical, 2),
            system_data: Rc::new(RefCell::new(SystemMonitorData::new())),
            net_prev: Rc::new(RefCell::new(None)),
        }
    }
    
    fn create_stat_card(title: &str) -> Box {
        let card = Box::new(Orientation::Vertical, 8);
        card.add_css_class("stat-card");
        
        let title_label = Label::new(None);
        title_label.set_markup(&format!("<b>{}</b>", title));
        title_label.set_halign(Align::Start);
        title_label.add_css_class("header-label");
        
        card.append(&title_label);
        card
    }
    
    fn update_stats(&self) {
        let mut sys = self.system_data.borrow_mut();
        sys.refresh();
        
        // Header info
        let uptime = sys.get_system_uptime();
        let proc_count = sys.get_process_count();
        
        self.uptime_label.set_text(&format!("⏱ Uptime: {}", uptime.formatted));
        self.process_count_label.set_text(&format!("🔄 Processes: {}", proc_count));
        
        // CPU
        let cpu = sys.get_cpu_info();
        let freq = sys.get_cpu_frequency();
        
        self.cpu_info_label.set_text(&format!(
            "{} cores • {} threads",
            cpu.physical_cores, cpu.cores
        ));
        
        if freq.current > 0 {
            self.cpu_freq_label.set_text(&format!(
                "Frequency: {} MHz",
                freq.current
            ));
        } else {
            self.cpu_freq_label.set_text("Frequency: N/A");
        }
        
        self.cpu_progress.set_fraction((cpu.usage / 100.0) as f64);
        self.cpu_progress.set_text(Some(&format!("{:.1}%", cpu.usage)));
        self.cpu_progress.set_show_text(true);
        
        // Memory
        let mem = sys.get_memory_info();
        self.mem_info_label.set_text(&format!(
            "{} MB / {} MB • Available: {} MB",
            mem.used, mem.total, mem.available
        ));
        self.mem_progress.set_fraction(mem.percent / 100.0);
        self.mem_progress.set_text(Some(&format!("{:.1}%", mem.percent)));
        self.mem_progress.set_show_text(true);
        
        // Swap
        let swap = sys.get_swap_info();
        if swap.total > 0 {
            self.swap_info_label.set_text(&format!(
                "{} MB / {} MB • Free: {} MB",
                swap.used, swap.total, swap.free
            ));
            self.swap_progress.set_fraction(swap.percent / 100.0);
            self.swap_progress.set_text(Some(&format!("{:.1}%", swap.percent)));
        } else {
            self.swap_info_label.set_text("Not configured");
            self.swap_progress.set_fraction(0.0);
            self.swap_progress.set_text(Some("N/A"));
        }
        self.swap_progress.set_show_text(true);
        
        // Disk
        let disk = sys.get_disk_info();
        self.disk_info_label.set_text(&format!(
            "{} GB / {} GB • Free: {} GB",
            disk.used, disk.total, disk.free
        ));
        self.disk_progress.set_fraction(disk.percent / 100.0);
        self.disk_progress.set_text(Some(&format!("{:.1}%", disk.percent)));
        self.disk_progress.set_show_text(true);
        
        // Network
        let net = sys.get_network_io();
        self.net_sent_label.set_text(&format!(
            "↑ Sent: {} MB ({} packets)",
            net.bytes_sent, net.packets_sent
        ));
        self.net_recv_label.set_text(&format!(
            "↓ Received: {} MB ({} packets)",
            net.bytes_recv, net.packets_recv
        ));
        
        let mut net_prev = self.net_prev.borrow_mut();
        if let Some(prev) = net_prev.as_ref() {
            let sent_speed = (net.bytes_sent as f64 - prev.bytes_sent as f64) * 1024.0;  // KB/s
            let recv_speed = (net.bytes_recv as f64 - prev.bytes_recv as f64) * 1024.0;  // KB/s
            self.net_speed_label.set_text(&format!(
                "Speed: ↑ {:.1} KB/s  ↓ {:.1} KB/s",
                sent_speed, recv_speed
            ));
        } else {
            self.net_speed_label.set_text("Speed: Calculating...");
        }
        *net_prev = Some(net);
        
        // Process list
        let processes = sys.get_top_processes_by_memory(15);
        
        // Clear existing children
        while let Some(child) = self.process_list_box.first_child() {
            self.process_list_box.remove(&child);
        }
        
        // Add header
        let header = Label::new(None);
        header.set_halign(Align::Start);
        header.set_markup(
            "<tt><b>   PID  Process Name                      RAM       %</b></tt>"
        );
        header.add_css_class("process-row");
        self.process_list_box.append(&header);
        
        // Add processes
        for proc in processes {
            let proc_label = Label::new(None);
            proc_label.set_halign(Align::Start);
            proc_label.set_markup(&format!(
                "<tt>{:>6}  {:<30}  <b>{:>5} MB</b>  {:>5.1}%</tt>",
                proc.pid,
                &proc.name.chars().take(30).collect::<String>(),
                proc.memory_mb,
                proc.memory_percent
            ));
            proc_label.add_css_class("process-row");
            self.process_list_box.append(&proc_label);
        }
    }
    
    fn build_ui(&self, app: &Application) {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("System Monitor")
            .default_width(700)
            .default_height(750)
            .build();
        
        // Apply CSS
        let provider = gtk4::CssProvider::new();
        provider.load_from_data(CSS_STYLE);
        gtk4::style_context_add_provider_for_display(
            &gtk4::gdk::Display::default().expect("Could not connect to display"),
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        
        // Main scrolled container
        let scrolled_main = ScrolledWindow::new();
        scrolled_main.set_policy(PolicyType::Never, PolicyType::Automatic);
        
        // Main container
        let main_box = Box::new(Orientation::Vertical, 10);
        main_box.set_margin_top(15);
        main_box.set_margin_bottom(15);
        main_box.set_margin_start(15);
        main_box.set_margin_end(15);
        
        // Header with system info
        let header_box = Box::new(Orientation::Horizontal, 20);
        header_box.add_css_class("stat-card");
        
        self.uptime_label.set_halign(Align::Start);
        self.uptime_label.add_css_class("info-label");
        
        self.process_count_label.set_halign(Align::End);
        self.process_count_label.set_hexpand(true);
        self.process_count_label.add_css_class("info-label");
        
        header_box.append(&self.uptime_label);
        header_box.append(&self.process_count_label);
        
        // CPU Section
        let cpu_card = Self::create_stat_card("CPU");
        self.cpu_info_label.set_halign(Align::Start);
        self.cpu_info_label.add_css_class("info-label");
        self.cpu_freq_label.set_halign(Align::Start);
        self.cpu_freq_label.add_css_class("info-label");
        
        cpu_card.append(&self.cpu_info_label);
        cpu_card.append(&self.cpu_freq_label);
        cpu_card.append(&self.cpu_progress);
        
        // Memory Section
        let mem_card = Self::create_stat_card("Memory");
        self.mem_info_label.set_halign(Align::Start);
        self.mem_info_label.add_css_class("info-label");
        
        mem_card.append(&self.mem_info_label);
        mem_card.append(&self.mem_progress);
        
        // Swap Section
        let swap_card = Self::create_stat_card("Swap");
        self.swap_info_label.set_halign(Align::Start);
        self.swap_info_label.add_css_class("info-label");
        
        swap_card.append(&self.swap_info_label);
        swap_card.append(&self.swap_progress);
        
        // Disk Section
        let disk_card = Self::create_stat_card("Disk (/)");
        self.disk_info_label.set_halign(Align::Start);
        self.disk_info_label.add_css_class("info-label");
        
        disk_card.append(&self.disk_info_label);
        disk_card.append(&self.disk_progress);
        
        // Network Section
        let net_card = Self::create_stat_card("Network");
        self.net_sent_label.set_halign(Align::Start);
        self.net_sent_label.add_css_class("info-label");
        self.net_recv_label.set_halign(Align::Start);
        self.net_recv_label.add_css_class("info-label");
        self.net_speed_label.set_halign(Align::Start);
        self.net_speed_label.add_css_class("value-label");
        
        net_card.append(&self.net_sent_label);
        net_card.append(&self.net_recv_label);
        net_card.append(&self.net_speed_label);
        
        // Process List Section
        let process_card = Self::create_stat_card("Top Processes by Memory");
        
        let scrolled_proc = ScrolledWindow::new();
        scrolled_proc.set_min_content_height(250);
        scrolled_proc.set_vexpand(true);
        scrolled_proc.set_child(Some(&self.process_list_box));
        
        process_card.append(&scrolled_proc);
        
        // Add all sections
        main_box.append(&header_box);
        main_box.append(&cpu_card);
        main_box.append(&mem_card);
        main_box.append(&swap_card);
        main_box.append(&disk_card);
        main_box.append(&net_card);
        main_box.append(&process_card);
        
        scrolled_main.set_child(Some(&main_box));
        window.set_child(Some(&scrolled_main));
        window.present();
    }
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id(APP_ID)
        .build();
    
    app.connect_activate(|app| {
        let monitor = Rc::new(SystemMonitorApp::new());
        monitor.build_ui(app);
        
        // Initial update
        monitor.update_stats();
        
        // Start periodic updates
        let monitor_clone = monitor.clone();
        glib::timeout_add_seconds_local(1, move || {
            monitor_clone.update_stats();
            glib::ControlFlow::Continue
        });
    });
    
    app.run()
}

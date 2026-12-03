use sysinfo::{Disks, MINIMUM_CPU_UPDATE_INTERVAL, Pid, ProcessesToUpdate, System};

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    symbols::Marker,
    text::{Line, Span},
    widgets::{
        Axis, Block, BorderType, Chart, Dataset, GraphType, LineGauge, Paragraph, Row, Sparkline,
        Table, TableState,
    },
};

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use crate::helpers::*;

const TICK_RATE: Duration = Duration::from_millis(500);
const RAM_COLOR: Color = Color::Magenta;

enum SortBy {
    Cpu,
    Memory,
}

struct ProcessRow {
    pid: u32,
    name: String,
    cpu: f32,
    memory_mb: u64,
}

pub struct App {
    running: bool,
    system: System,
    disks: Disks,
    host_name: String,
    os_name: String,
    cpu_history: VecDeque<f64>,
    ram_history: VecDeque<f64>,
    sort_by: SortBy,
    processes: Vec<ProcessRow>,
    table_state: TableState,
}

impl App {
    pub fn new() -> Self {
        let mut system = System::new_all().expect("Unable to get system informmation");
        std::thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);
        system.refresh_cpu_all();

        let mut app = Self {
            running: true,
            system,
            disks: Disks::new_with_refreshed_list().unwrap(),
            host_name: System::host_name().unwrap_or_else(|_| "unknown".into()),
            os_name: System::long_os_version().unwrap_or_else(|_| "unknown OS".into()),
            cpu_history: VecDeque::with_capacity(HISTORY_LEN),
            ram_history: VecDeque::with_capacity(HISTORY_LEN),
            processes: Vec::new(),
            table_state: TableState::default().with_selected(0),
            sort_by: SortBy::Cpu,
        };

        app.on_tick();
        app
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        let mut last_tick: Instant = Instant::now();

        while self.running {
            terminal.draw(|frame| self.render(frame))?;

            let timeout: Duration = TICK_RATE.saturating_sub(last_tick.elapsed());

            if event::poll(timeout)?
                && let Event::Key(key) = event::read()?
            {
                self.handle_key(key);
            }

            if last_tick.elapsed() >= TICK_RATE {
                self.on_tick();
                last_tick = Instant::now();
            }
        }

        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            // Only register key down, not key up too.
            return;
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.running = false,
            KeyCode::Down | KeyCode::Char('j') => self.table_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.table_state.select_previous(),
            KeyCode::Char('c') => {
                self.sort_by = SortBy::Cpu;
                self.sort_processes();
            }
            KeyCode::Char('m') => {
                self.sort_by = SortBy::Memory;
                self.sort_processes();
            }
            KeyCode::Char('x') => {
                self.kill_process();
            }
            _ => {}
        }
    }

    fn on_tick(&mut self) {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.disks.refresh(true);
        self.system.refresh_processes(ProcessesToUpdate::All, true);

        push_history(&mut self.cpu_history, self.system.global_cpu_usage() as f64);
        let ram = percent(self.system.used_memory(), self.system.total_memory());
        push_history(&mut self.ram_history, ram);

        self.collect_processes();
    }

    fn get_selected_pid(&mut self) -> u32 {
        self.table_state
            .selected()
            .and_then(|index| self.processes.get(index))
            .map(|process| process.pid)
            .expect("PID not found")
    }

    fn kill_process(&mut self) {
        let selected_pid = self.get_selected_pid();
        let process = self.system.process(Pid::from_u32(selected_pid)).unwrap();

        process.kill();
    }

    fn collect_processes(&mut self) {
        let cores = self.system.cpus().len().max(1) as f32;
        self.processes = self
            .system
            .processes()
            .values()
            .map(|p| ProcessRow {
                pid: p.pid().as_u32(),
                name: p.name().to_string_lossy().into_owned(),
                cpu: p.cpu_usage() / cores,
                memory_mb: p.memory() / 1024 / 1024,
            })
            .collect();

        self.sort_processes();
    }

    fn sort_processes(&mut self) {
        match self.sort_by {
            SortBy::Cpu => self.processes.sort_by(|a, b| b.cpu.total_cmp(&a.cpu)),
            SortBy::Memory => self.processes.sort_by_key(|a| std::cmp::Reverse(a.memory_mb)),
        }
    }

    fn render(&mut self, frame: &mut Frame) {
        let core_rows = self.system.cpus().len().div_ceil(2) as u16;
        let top_height = (core_rows + 3).max(5) + 2;

        let [header, top, history, processes, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(top_height),
            Constraint::Length(10),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        let [cpu, memory] =
            Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(top);

        self.render_header(frame, header);
        self.render_cpu(frame, cpu);
        self.render_memory(frame, memory);
        self.render_history(frame, history);
        self.render_processes(frame, processes);
        self.render_footer(frame, footer);
    }

    fn render_header(&mut self, frame: &mut Frame, area: Rect) {
        let sep = Span::styled(" | ", MUTED);
        let uptime = System::uptime().unwrap_or(0);

        let line: Line = Line::from(vec![
            "Murid Monitor".bold().fg(ACCENT),
            sep.clone(),
            self.host_name.clone().bold(),
            sep.clone(),
            Span::raw(format!("up {}h {}m", uptime / 3600, uptime % 3600 / 60)),
            sep.clone(),
            self.os_name.clone().bold(),
        ]);

        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(MUTED);

        frame.render_widget(Paragraph::new(line).block(block), area);
    }

    fn render_footer(&mut self, frame: &mut Frame, area: Rect) {
        let key = |k: &'static str, desc: &'static str| {
            [
                Span::styled(format!(" {k} "), Style::new().fg(Color::Black).bg(ACCENT)),
                Span::styled(format!(" {desc}\t "), MUTED),
            ]
        };

        let spans: Vec<Span> = [
            key("q", "quit"),
            key("j", "down"),
            key("k", "up"),
            key("c", "sort by cpu"),
            key("m", "sort by memory"),
            key("x", "kill process"),
        ]
        .into_iter()
        .flatten()
        .collect();

        frame.render_widget(Line::from(spans), area);
    }

    fn render_cpu(&mut self, frame: &mut Frame, area: Rect) {
        let average: f32 = self.system.global_cpu_usage();
        let block = panel(&format!("CPU {average:.0}%"));

        let inner = block.inner(area);
        frame.render_widget(block, area);

        let core_rows = self.system.cpus().len().div_ceil(2) as u16;

        let [cores_area, spark_area] =
            Layout::vertical([Constraint::Length(core_rows), Constraint::Fill(1)])
                .spacing(2)
                .areas(inner);

        let [left, right] = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)])
            .spacing(2)
            .areas(cores_area);

        for (i, cpu) in self.system.cpus().iter().enumerate() {
            let usage = cpu.usage() as f64;
            let column = if i % 2 == 0 { left } else { right };
            let row = Rect {
                y: column.y + (i / 2) as u16,
                height: 1,
                ..column
            };

            let gauge = LineGauge::default()
                .ratio((usage / 100.0).clamp(0.0, 1.0))
                .label(format!("{i:>2} {usage:>3.0}"))
                .filled_symbol("█")
                .unfilled_symbol("▒")
                .filled_style(level_color(usage))
                .unfilled_style(MUTED);

            frame.render_widget(gauge, row);
        }

        let width = spark_area.width as usize;
        let skip = self.cpu_history.len().saturating_sub(width);

        let data: Vec<u64> = self
            .cpu_history
            .iter()
            .skip(skip)
            .map(|v| *v as u64)
            .collect();

        let sparkline = Sparkline::default().data(&data).max(100).style(ACCENT);
        frame.render_widget(sparkline, spark_area);
    }

    fn render_memory(&self, frame: &mut Frame, area: Rect) {
        let block = panel("Memory");
        let inner = block.inner(area);
        frame.render_widget(block, area);

        let [ram_area, swap_area, disk_area] = Layout::vertical([Constraint::Length(1); 3])
            .spacing(1)
            .areas(inner);

        let sys = &self.system;

        frame.render_widget(
            usage_gauge("RAM", sys.used_memory(), sys.total_memory()),
            ram_area,
        );

        frame.render_widget(
            usage_gauge("SWAP", sys.used_swap(), sys.total_swap()),
            swap_area,
        );

        if let Some(disk) = self.disks.first() {
            let total = disk.total_space();
            let used = total - disk.available_space();
            let label = format!("Disk {}", disk.mount_point().display());
            frame.render_widget(usage_gauge(&label, used, total), disk_area);
        }
    }

    fn render_history(&self, frame: &mut Frame, area: Rect) {
        let cpu_points = to_points(&self.cpu_history);
        let ram_points = to_points(&self.ram_history);

        let dataset = vec![
            Dataset::default()
                .name("cpu")
                .marker(Marker::Braille)
                .graph_type(GraphType::Line)
                .style(ACCENT)
                .data(&cpu_points),
            Dataset::default()
                .name("ram")
                .marker(Marker::Braille)
                .graph_type(GraphType::Line)
                .style(RAM_COLOR)
                .data(&ram_points),
        ];

        let x_axis = Axis::default()
            .bounds([0.0, (HISTORY_LEN - 1) as f64])
            .labels(["60s ago", "30s", "now"])
            .style(MUTED);

        let y_axis = Axis::default()
            .bounds([0.0, 100.0])
            .labels(["0%", "50%", "100%"])
            .style(MUTED);

        let legend = Line::from(vec!["cpu".fg(ACCENT), "ram".fg(RAM_COLOR)]).right_aligned();
        let block = panel("History 60s").title_top(legend);

        let chart = Chart::new(dataset)
            .block(block)
            .x_axis(x_axis)
            .y_axis(y_axis)
            .legend_position(None);

        frame.render_widget(chart, area);
    }

    fn render_processes(&mut self, frame: &mut Frame, area: Rect) {
        let sort_name = match self.sort_by {
            SortBy::Cpu => "CPU",
            SortBy::Memory => "Memory",
        };

        let rows = self.processes.iter().map(|p| {
            Row::new([
                p.pid.to_string(),
                p.name.clone(),
                format!("{:.1}", p.cpu),
                format!("{} MB", p.memory_mb),
            ])
        });

        let header =
            Row::new(["PID", "Name", "CPU", "Memory"]).style(Style::new().fg(ACCENT).bold());

        let widths = [
            Constraint::Length(8),
            Constraint::Fill(1),
            Constraint::Length(7),
            Constraint::Length(10),
        ];

        let table = Table::new(rows, widths)
            .header(header)
            .block(panel(&format!("Processes sorted by {}", sort_name)))
            .row_highlight_style(Style::new().bg(Color::Blue).fg(Color::White).bold())
            .highlight_symbol("▶ ");

        frame.render_stateful_widget(table, area, &mut self.table_state);
    }
}

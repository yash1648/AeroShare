//! Terminal UI — feature-gated behind `tui` feature.
//!
//! Provides an interactive terminal interface for peer management,
//! active transfer monitoring, and file transfers using `ratatui` + `crossterm`.
//!
//! Usage: `aeroshare tui`
//!
//! # Panels
//! - **Peers** — discovered peers on the LAN, auto-refreshing
//! - **Transfers** — active and recently completed transfers with progress bars
//! - **Status bar** — keybindings and connection info

#![cfg(feature = "tui")]

use std::io;
use std::sync::Arc;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::ExecutableCommand;
use ratatui::prelude::*;
use ratatui::widgets::*;
use tokio::sync::RwLock;

use crate::daemon::{Daemon, DaemonState};
use crate::discovery::peer::Peer;
use crate::transfer::{Transfer, TransferStatus};

/// Run the TUI application. Starts the daemon internally.
pub async fn run_tui(
    port_range: &str,
    max_transfers: u32,
    output_dir: Option<String>,
    auto_accept: bool,
    from: Option<String>,
    max_size: u64,
) -> anyhow::Result<()> {
    let daemon = Daemon::start(port_range, max_transfers, output_dir, auto_accept, from, max_size).await?;
    let state = daemon.state.clone();

    // Spawn the daemon run loop in a background task
    let daemon_handle = tokio::spawn(async move {
        if let Err(e) = daemon.run().await {
            tracing::error!("Daemon error: {e}");
        }
    });

    // Run the TUI
    let result = TuiApp::new(state).run().await;

    // Shutdown daemon on TUI exit
    daemon_handle.abort();
    result
}

// ─── Application State ──────────────────────────────────────────────────

/// Snapshot of daemon state for the TUI render cycle.
struct TuiSnapshot {
    peers: Vec<Peer>,
    transfers: Vec<Transfer>,
}

/// Shared TUI application state.
struct TuiApp {
    /// Reference to daemon state for reads.
    state: Arc<RwLock<DaemonState>>,
    /// Currently selected panel.
    active_panel: Panel,
    /// Whether to quit.
    quit: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Peers,
    Transfers,
    Help,
}

impl TuiApp {
    fn new(state: Arc<RwLock<DaemonState>>) -> Self {
        Self {
            state,
            active_panel: Panel::Peers,
            quit: false,
        }
    }

    /// Take a read-only snapshot of daemon state.
    async fn snapshot(&self) -> TuiSnapshot {
        let s = self.state.read().await;
        TuiSnapshot {
            peers: s.peers.all().into_iter().cloned().collect(),
            transfers: s.transfers.all().into_iter().cloned().collect(),
        }
    }

    /// Main TUI event loop.
    async fn run(&mut self) -> anyhow::Result<()> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        stdout.execute(EnterAlternateScreen)?;
        let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;
        terminal.hide_cursor()?;

        let tick_rate = Duration::from_millis(250);
        let mut last_tick = tokio::time::Instant::now();

        while !self.quit {
            // Snapshot state before the sync render cycle
            let snapshot = self.snapshot().await;

            terminal.draw(|frame| self.render(frame, &snapshot))?;

            let timeout = tick_rate
                .checked_sub(last_tick.elapsed())
                .unwrap_or_default();

            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        self.handle_key(key);
                    }
                }
            }

            if last_tick.elapsed() >= tick_rate {
                last_tick = tokio::time::Instant::now();
            }
        }

        terminal.show_cursor()?;
        disable_raw_mode()?;
        let mut stdout = io::stdout();
        stdout.execute(LeaveAlternateScreen)?;

        Ok(())
    }

    /// Handle keyboard input.
    fn handle_key(&mut self, key: crossterm::event::KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
            KeyCode::Char('1') => self.active_panel = Panel::Peers,
            KeyCode::Char('2') => self.active_panel = Panel::Transfers,
            KeyCode::Char('3') => self.active_panel = Panel::Help,
            KeyCode::Tab => {
                self.active_panel = match self.active_panel {
                    Panel::Peers => Panel::Transfers,
                    Panel::Transfers => Panel::Help,
                    Panel::Help => Panel::Peers,
                };
            }
            _ => {}
        }
    }

    // ─── Rendering ───────────────────────────────────────────────────

    fn render(&self, frame: &mut Frame<'_>, snapshot: &TuiSnapshot) {
        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Title bar
                Constraint::Min(0),    // Main content
                Constraint::Length(3), // Status bar
            ])
            .split(frame.area());

        self.render_title(frame, layout[0]);
        self.render_main(frame, layout[1], snapshot);
        self.render_status(frame, layout[2]);
    }

    fn render_title(&self, frame: &mut Frame<'_>, area: Rect) {
        let title = Paragraph::new("AeroShare — Zero-config LAN File Transfer")
            .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center);
        frame.render_widget(title, area);
    }

    fn render_status(&self, frame: &mut Frame<'_>, area: Rect) {
        let keys = "[1] Peers  [2] Transfers  [3] Help  [Tab] Next  [q] Quit";
        let status = Paragraph::new(keys)
            .style(Style::default().fg(Color::White).bg(Color::Blue));
        frame.render_widget(status, area);
    }

    fn render_main(&self, frame: &mut Frame<'_>, area: Rect, snapshot: &TuiSnapshot) {
        match self.active_panel {
            Panel::Peers => self.render_peers(frame, area, snapshot),
            Panel::Transfers => self.render_transfers(frame, area, snapshot),
            Panel::Help => self.render_help(frame, area),
        }
    }

    /// Render the peers panel.
    fn render_peers(&self, frame: &mut Frame<'_>, area: Rect, snapshot: &TuiSnapshot) {
        let count = snapshot.peers.len();
        let title = format!(" Peers ({count}) ");

        let items: Vec<ListItem<'_>> = if snapshot.peers.is_empty() {
            vec![ListItem::new("  No peers discovered yet...")]
        } else {
            snapshot.peers.iter().map(|p| {
                let device = if p.id.0.len() >= 16 {
                    format!("{}..{}", &p.id.0[..8], &p.id.0[p.id.0.len()-8..])
                } else {
                    p.id.0.clone()
                };
                let line = format!(
                    "  {:15}  v{}  {:6}  {}",
                    p.display_name,
                    p.version,
                    p.os,
                    device,
                );
                ListItem::new(line)
            }).collect()
        };

        let list = List::new(items)
            .block(
                Block::default()
                    .title(title)
                    .borders(Borders::ALL)
                    .border_style(if self.active_panel == Panel::Peers {
                        Style::default().fg(Color::Yellow)
                    } else {
                        Style::default()
                    }),
            );

        frame.render_widget(list, area);
    }

    /// Render the transfers panel.
    fn render_transfers(&self, frame: &mut Frame<'_>, area: Rect, snapshot: &TuiSnapshot) {
        let count = snapshot.transfers.len();
        let title = format!(" Transfers ({count}) ");

        let items: Vec<ListItem<'_>> = if snapshot.transfers.is_empty() {
            vec![ListItem::new("  No active transfers.")]
        } else {
            snapshot.transfers.iter().map(|t| {
                let pct = t.progress();
                let status_str = match &t.status {
                    TransferStatus::Transferring => format!("[{:5.1}%]", pct),
                    TransferStatus::Completed => "[ Done ]".to_string(),
                    TransferStatus::Cancelled => "[Cancel]".to_string(),
                    TransferStatus::Pending => "[Start.]".to_string(),
                    TransferStatus::Handshaking => "[Handshake]".to_string(),
                    TransferStatus::Verifying => "[Verify ]".to_string(),
                    TransferStatus::Failed => "[Failed ]".to_string(),
                };
                let dir = match t.direction {
                    crate::transfer::Direction::Send => "↑",
                    crate::transfer::Direction::Receive => "↓",
                };
                let short_name = if t.file_name.len() > 30 {
                    format!("{}...", &t.file_name[..27])
                } else {
                    t.file_name.clone()
                };
                Line::from(format!("  {dir} {status_str}  {short_name}"))
            }).map(ListItem::new).collect()
        };

        let list = List::new(items)
            .block(
                Block::default()
                    .title(title)
                    .borders(Borders::ALL)
                    .border_style(if self.active_panel == Panel::Transfers {
                        Style::default().fg(Color::Yellow)
                    } else {
                        Style::default()
                    }),
            );

        frame.render_widget(list, area);
    }

    /// Render the help panel.
    fn render_help(&self, frame: &mut Frame<'_>, area: Rect) {
        let help_text = vec![
            Line::from(Span::styled("AeroShare TUI", Style::default().add_modifier(Modifier::BOLD))),
            Line::from(""),
            Line::from("Keybindings:"),
            Line::from("  1          — Peers panel"),
            Line::from("  2          — Transfers panel"),
            Line::from("  3          — Help panel"),
            Line::from("  Tab        — Next panel"),
            Line::from("  q / Esc    — Quit"),
            Line::from(""),
            Line::from("The daemon runs in the background while TUI is active."),
            Line::from("Use `aeroshare send` from another terminal to send files."),
        ];

        let paragraph = Paragraph::new(help_text)
            .block(
                Block::default()
                    .title(" Help ")
                    .borders(Borders::ALL)
                    .border_style(if self.active_panel == Panel::Help {
                        Style::default().fg(Color::Yellow)
                    } else {
                        Style::default()
                    }),
            )
            .alignment(Alignment::Left);

        frame.render_widget(paragraph, area);
    }
}

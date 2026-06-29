//! `clap` command definitions for AeroShare CLI.

use clap::{Parser, Subcommand, ValueEnum};

/// Zero-config LAN file transfer — discover peers and transfer files at full network speed.
#[derive(Parser, Debug)]
#[command(name = "aeroshare")]
#[command(about = "Zero-config LAN file transfer", long_about = None)]
#[command(version, propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    /// Path to config directory
    #[arg(long = "config-dir", global = true)]
    pub config_dir: Option<String>,

    /// Path to data directory
    #[arg(long = "data-dir", global = true)]
    pub data_dir: Option<String>,

    /// Log level (trace/debug/info/warn/error)
    #[arg(long = "log-level", global = true, default_value = "info")]
    pub log_level: String,

    /// Disable colored output
    #[arg(long = "no-color", global = true, default_value_t = false)]
    pub no_color: bool,

    /// Increase verbosity
    #[arg(short = 'v', long = "verbose", global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Start the background daemon (listener + discovery)
    Daemon(DaemonArgs),

    /// Discover peers on the local network
    Discover(DiscoverArgs),

    /// Send a file or directory to a peer
    Send(SendArgs),

    /// Set up to receive files (auto-started by daemon)
    Receive(ReceiveArgs),

    /// View daemon and transfer status
    Status(StatusArgs),

    /// Cancel an active transfer
    Cancel(CancelArgs),

    /// View transfer history
    History(HistoryArgs),

    /// Manage configuration
    Config(ConfigArgs),

    /// Show version information
    Version,

    /// Generate shell completions
    Completions(CompletionsArgs),

    /// Generate man page
    Man(ManArgs),

    /// Launch the terminal UI (TUI)
    Tui(TuiArgs),

    /// Start the web UI server (accessible from any device on the LAN)
    Web(WebArgs),
}

// ─── Daemon ─────────────────────────────────────────────────────────────

#[derive(clap::Args, Debug)]
pub struct DaemonArgs {
    /// Fork to background
    #[arg(long, default_value_t = false)]
    pub background: bool,

    /// TCP port range for transfers (e.g. 50000-51000)
    #[arg(long = "port-range", default_value = "49152-65535")]
    pub port_range: String,

    /// Max concurrent transfers
    #[arg(long = "max-transfers", default_value_t = 4)]
    pub max_transfers: u32,

    /// Write PID to file
    #[arg(long = "pid-file")]
    pub pid_file: Option<String>,

    /// Only accept from specific peer fingerprint
    #[arg(long)]
    pub from: Option<String>,

    /// Auto-accept without prompting
    #[arg(long = "auto-accept", default_value_t = false)]
    pub auto_accept: bool,

    /// Max file size in bytes (e.g. 1073741824 for 1 GB). 0 = unlimited.
    #[arg(long = "max-size", default_value_t = 0)]
    pub max_size: u64,
}

// ─── Discover ───────────────────────────────────────────────────────────

#[derive(clap::Args, Debug)]
pub struct DiscoverArgs {
    /// Continuously watch for peers
    #[arg(long, default_value_t = false)]
    pub watch: bool,

    /// Discovery timeout in seconds
    #[arg(long, default_value_t = 3)]
    pub timeout: u64,

    /// Filter by operating system
    #[arg(long)]
    pub os: Option<String>,

    /// Output as JSON
    #[arg(long, default_value_t = false)]
    pub json: bool,
}

// ─── Send ───────────────────────────────────────────────────────────────

#[derive(clap::Args, Debug)]
pub struct SendArgs {
    /// Path(s) to file(s) or directory to send
    #[arg(required = true)]
    pub paths: Vec<String>,

    /// Peer display name
    #[arg(long)]
    pub to: Option<String>,

    /// Peer IP address (skip discovery)
    #[arg(long)]
    pub ip: Option<String>,

    /// Peer port (with --ip)
    #[arg(long)]
    pub port: Option<u16>,

    /// Compress directories before send
    #[arg(long, default_value_t = false)]
    pub compress: bool,

    /// Force encryption
    #[arg(long, default_value_t = true)]
    pub encrypt: bool,

    /// Show progress bar
    #[arg(long, default_value_t = true)]
    pub progress: bool,

    /// Bandwidth limit (KB/s, 0 = unlimited)
    #[arg(long = "speed-limit", default_value_t = 0)]
    pub speed_limit: u64,
}

// ─── Receive ────────────────────────────────────────────────────────────

#[derive(clap::Args, Debug)]
pub struct ReceiveArgs {
    /// Download directory
    #[arg(short, long = "output", default_value = "~/Downloads/AeroShare/")]
    pub output_dir: String,

    /// Only accept from specific peer
    #[arg(long)]
    pub from: Option<String>,

    /// Auto-accept without prompting
    #[arg(long = "auto-accept", default_value_t = false)]
    pub auto_accept: bool,

    /// Max file size (e.g. 1G, 500M). 0 = unlimited.
    #[arg(long = "max-size", default_value_t = 0)]
    pub max_size: u64,
}

// ─── Status ─────────────────────────────────────────────────────────────

#[derive(clap::Args, Debug)]
pub struct StatusArgs {
    /// Show active transfers
    #[arg(long, default_value_t = false)]
    pub transfers: bool,

    /// Show peer list
    #[arg(long, default_value_t = false)]
    pub peers: bool,

    /// JSON output
    #[arg(long, default_value_t = false)]
    pub json: bool,

    /// Continuous monitoring
    #[arg(long, default_value_t = false)]
    pub watch: bool,
}

// ─── Cancel ─────────────────────────────────────────────────────────────

#[derive(clap::Args, Debug)]
pub struct CancelArgs {
    /// Cancel by transfer ID
    #[arg(long)]
    pub id: Option<String>,

    /// Cancel all transfers to a peer
    #[arg(long)]
    pub peer: Option<String>,

    /// Cancel all transfers
    #[arg(long, default_value_t = false)]
    pub all: bool,
}

// ─── History ────────────────────────────────────────────────────────────

#[derive(clap::Args, Debug)]
pub struct HistoryArgs {
    /// Maximum entries to show
    #[arg(long, default_value_t = 10)]
    pub limit: usize,

    /// Filter by direction (send / receive)
    #[arg(long)]
    pub direction: Option<String>,

    /// Output as JSON
    #[arg(long, default_value_t = false)]
    pub json: bool,
}

// ─── Config ─────────────────────────────────────────────────────────────

#[derive(clap::Args, Debug)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub action: Option<ConfigAction>,
}

#[derive(Subcommand, Debug)]
pub enum ConfigAction {
    /// View current config
    Show,
    /// Set a config value
    Set {
        /// Config key
        key: String,
        /// Config value
        value: String,
    },
    /// Reset to defaults
    Reset,
}

// ─── TUI ─────────────────────────────────────────────────────────────────

#[derive(clap::Args, Debug)]
pub struct TuiArgs {
    /// TCP port range for transfers
    #[arg(long = "port-range", default_value = "49152-65535")]
    pub port_range: String,

    /// Max concurrent transfers
    #[arg(long = "max-transfers", default_value_t = 4)]
    pub max_transfers: u32,

    /// Download directory
    #[arg(long = "output")]
    pub output_dir: Option<String>,

    /// Only accept from specific peer fingerprint
    #[arg(long)]
    pub from: Option<String>,

    /// Auto-accept without prompting
    #[arg(long = "auto-accept", default_value_t = false)]
    pub auto_accept: bool,

    /// Max file size in bytes (0 = unlimited)
    #[arg(long = "max-size", default_value_t = 0)]
    pub max_size: u64,
}

// ─── Completions ─────────────────────────────────────────────────────────

#[derive(clap::Args, Debug)]
pub struct CompletionsArgs {
    /// Shell to generate completions for
    #[arg(value_enum)]
    pub shell: ShellVariant,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum ShellVariant {
    Bash,
    Zsh,
    Fish,
    PowerShell,
    Elvish,
}

// ─── Man Page ────────────────────────────────────────────────────────────

#[derive(clap::Args, Debug)]
pub struct ManArgs {
    /// Output file path (prints to stdout if omitted)
    #[arg(short, long)]
    pub output: Option<String>,
}

// ─── Web UI ──────────────────────────────────────────────────────────────

#[derive(clap::Args, Debug)]
pub struct WebArgs {
    /// Port for the web UI server
    #[arg(long = "web-port", default_value_t = 5000)]
    pub web_port: u16,

    /// TCP port range for incoming transfers
    #[arg(long = "port-range", default_value = "49152-65535")]
    pub port_range: String,

    /// Max concurrent incoming transfers
    #[arg(long = "max-transfers", default_value_t = 4)]
    pub max_transfers: u32,

    /// Directory for received files
    #[arg(long = "output")]
    pub output_dir: Option<String>,

    /// Auto-accept incoming transfers without prompting
    #[arg(long = "auto-accept", default_value_t = true)]
    pub auto_accept: bool,
}

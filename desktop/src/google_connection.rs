use std::io;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use rune::{Tx, WakeKey};

const MCP_ADDRESS: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 8000);
const STARTUP_TIMEOUT: Duration = Duration::from_secs(60);
const CONNECTION_WAKE: WakeKey = WakeKey::new(1);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Status {
    #[default]
    Ready,
    Starting,
    SigningIn,
    Connected,
    Failed(&'static str),
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Attempt {
    #[default]
    Manual,
    Auto,
}

#[derive(Default)]
pub(crate) struct GoogleConnection {
    status: Status,
    server: Option<Process>,
    client: Option<Process>,
    startup_deadline: Option<Instant>,
    attempt: Attempt,
}

impl GoogleConnection {
    pub(crate) fn status(&self) -> Status {
        self.status
    }

    pub(crate) fn connect(&mut self) {
        if !matches!(self.status, Status::Ready | Status::Failed(_)) {
            return;
        }
        self.begin(Attempt::Manual);
    }

    /// Reconnect from the saved SQLite login when the app starts.
    pub(crate) fn auto_connect(&mut self) {
        if self.status != Status::Ready || !saved_login_exists() {
            return;
        }
        self.begin(Attempt::Auto);
    }

    fn begin(&mut self, attempt: Attempt) {
        self.attempt = attempt;

        if server_listening() {
            self.start_client();
            return;
        }

        match Process::launch(&[]) {
            Ok(server) => {
                self.server = Some(server);
                self.startup_deadline = Some(Instant::now() + STARTUP_TIMEOUT);
                self.status = Status::Starting;
            }
            Err(_) => self.status = Status::Failed("Couldn’t start MCP"),
        }
    }

    pub(crate) fn poll(&mut self, tx: &mut Tx) -> bool {
        let previous = self.status;

        if let Some(server) = &mut self.server
            && !matches!(server.0.try_wait(), Ok(None))
        {
            self.server = None;
            self.client = None;
            self.status = Status::Failed(if previous == Status::Starting {
                "Couldn’t start MCP"
            } else {
                "MCP server stopped"
            });
        }

        match self.status {
            Status::Starting if server_listening() => self.start_client(),
            Status::Starting
                if self
                    .startup_deadline
                    .is_some_and(|end| Instant::now() >= end) =>
            {
                self.server = None;
                self.status = Status::Failed("MCP startup timed out");
            }
            Status::SigningIn => self.poll_sign_in(),
            Status::Connected if self.server.is_none() && !server_listening() => {
                self.status = Status::Failed("MCP server stopped");
            }
            _ => {}
        }

        match self.status {
            Status::Starting | Status::SigningIn => {
                tx.wake_after_key(CONNECTION_WAKE, Duration::from_millis(200));
            }
            Status::Connected => tx.wake_after_key(CONNECTION_WAKE, Duration::from_secs(2)),
            _ if previous != self.status => tx.cancel_wake(CONNECTION_WAKE),
            _ => {}
        }

        self.status != previous
    }

    fn start_client(&mut self) {
        self.startup_deadline = None;
        let args: &[&str] = match self.attempt {
            Attempt::Manual => &["--connect"],
            Attempt::Auto => &["--auto-connect"],
        };
        match Process::launch(args) {
            Ok(client) => {
                self.client = Some(client);
                self.status = Status::SigningIn;
            }
            Err(_) => self.status = Status::Failed("Couldn’t open sign-in"),
        }
    }

    fn poll_sign_in(&mut self) {
        let Some(client) = &mut self.client else {
            return;
        };
        let exit = match client.0.try_wait() {
            Ok(None) => return,
            Ok(Some(exit)) => exit,
            Err(_) => {
                self.client = None;
                self.status = Status::Failed("Sign-in failed");
                return;
            }
        };
        self.client = None;
        if exit.success() {
            self.status = Status::Connected;
        } else if self.attempt == Attempt::Auto && exit.code() == Some(3) {
            // No saved login, or the refresh token was revoked: fall back to
            // the manual Connect button instead of showing a failure.
            self.server = None;
            self.status = Status::Ready;
        } else {
            self.status = Status::Failed(if self.attempt == Attempt::Auto {
                "Couldn’t reconnect"
            } else {
                "Sign-in failed"
            });
        }
    }
}

fn saved_login_exists() -> bool {
    let db = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../backend/connections/google/.state/workspace_mcp.sqlite3");
    if db.exists() {
        return true;
    }
    home_dir()
        .map(|home| home.join(".workspace-mcp/cli-tokens/mcp-oauth-token"))
        .is_some_and(|legacy| legacy.exists())
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

fn server_listening() -> bool {
    TcpStream::connect_timeout(&MCP_ADDRESS, Duration::from_millis(30)).is_ok()
}

struct Process(Child);

impl Process {
    fn launch(args: &[&str]) -> io::Result<Self> {
        let launcher =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../backend/connections/google/start.sh");
        let mut command = Command::new("sh");
        command
            .arg(launcher)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null());

        // The uv launcher runs the server or OAuth client as a child process.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);

        command.spawn().map(Self)
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(None)) {
            return;
        }

        #[cfg(unix)]
        let _ = Command::new("/bin/kill")
            .args(["-TERM", "--", &format!("-{}", self.0.id())])
            .status();

        #[cfg(not(unix))]
        let _ = self.0.kill();

        let _ = self.0.wait();
    }
}

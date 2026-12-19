use std::io;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::Path;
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

#[derive(Default)]
pub(crate) struct GoogleConnection {
    status: Status,
    server: Option<Process>,
    client: Option<Process>,
    startup_deadline: Option<Instant>,
}

impl GoogleConnection {
    pub(crate) fn status(&self) -> Status {
        self.status
    }

    pub(crate) fn connect(&mut self) {
        if !matches!(self.status, Status::Ready | Status::Failed(_)) {
            return;
        }

        if server_listening() {
            self.start_sign_in();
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
            Status::Starting if server_listening() => self.start_sign_in(),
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

    fn start_sign_in(&mut self) {
        self.startup_deadline = None;
        match Process::launch(&["--connect"]) {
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
        self.status = match client.0.try_wait() {
            Ok(None) => return,
            Ok(Some(exit)) if exit.success() => Status::Connected,
            _ => Status::Failed("Sign-in failed"),
        };
        self.client = None;
    }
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

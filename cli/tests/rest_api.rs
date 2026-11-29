//! THE REST API OF cfgs (the fleet's REST doctrine, ao-ao
//! docs/md/rest-api.md): `aoex-cfgs serve` is its REST API. Pinned here:
//! `serve --help` names it, and a server started on a free loopback port
//! over a temporary estate answers its health route (no session needed),
//! lists its activities and serves its OpenAPI document. The server is
//! stopped by its PID.

use std::io::{Read, Write};
use std::process::{Command, Stdio};

const FAMILY: &str = "cfgs";
const BIN: &str = env!("CARGO_BIN_EXE_aoex-cfgs");

fn get(port: u16, path: &str) -> String {
    let mut body = String::new();
    for _ in 0..100 {
        if let Ok(mut s) = std::net::TcpStream::connect(("127.0.0.1", port)) {
            write!(s, "GET {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").unwrap();
            s.read_to_string(&mut body).unwrap();
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    body
}

#[test]
fn serve_is_the_families_rest_api() {
    let out = Command::new(BIN).args(["serve", "--help"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    assert!(text.contains(&format!("the REST API of {FAMILY}")), "{text}");

    let dir = tempfile::tempdir().unwrap();
    let mut child = Command::new(BIN)
        .args(["serve", "--listen", "127.0.0.1:0"])
        .env("AO_HOME", dir.path().join("home"))
        .env("AO_DATA", dir.path().join("data"))
        .env("AO_USERS_FILE", dir.path().join("no-accounts.toml"))
        .env("HOME", dir.path().join("user"))
        .env_remove("AO_SESSION")
        .env_remove("AO_CFGS_CATALOGUE_ROOT")
        .env_remove("AO_STND_CATALOGUE_DIR")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let port = served_port(&mut child);
    let health = get(port, &format!("/api/v1/{FAMILY}/health"));
    let list = get(port, &format!("/api/v1/{FAMILY}"));
    let openapi = get(port, &format!("/api/v1/{FAMILY}/openapi.json"));
    let _ = Command::new("kill").arg(child.id().to_string()).status();
    let _ = child.wait();
    assert!(health.starts_with("HTTP/1.1 200") && health.contains("\"ok\":true"), "{health}");
    assert!(list.starts_with("HTTP/1.1 200") && list.contains("\"name\":"), "{list}");
    assert!(openapi.starts_with("HTTP/1.1 200") && openapi.contains(&format!("/api/v1/{FAMILY}/")), "{openapi}");
}

/// THE PORT THE SERVER SAYS IT LISTENS ON. The test asks for port 0: the OS
/// chooses the port at the server's own bind, and the server holds it from
/// then on. A port the test chose itself — a listener bound and dropped —
/// is free for anyone until the server binds it: on a busy host a neighbour
/// takes it in between, and the test talks to a stranger (or the server
/// cannot bind). The rest of the server's stderr is read away on a thread,
/// so the server never waits on a full pipe.
fn served_port(child: &mut std::process::Child) -> u16 {
    use std::io::BufRead;
    let mut err = std::io::BufReader::new(child.stderr.take().expect("the server's stderr is piped"));
    let mut said = String::new();
    loop {
        let mut line = String::new();
        if err.read_line(&mut line).unwrap_or(0) == 0 {
            panic!("the server ended without saying where it listens:\n{said}");
        }
        if let Some(at) = line.find("listens on http://127.0.0.1:") {
            let digits: String = line[at + "listens on http://127.0.0.1:".len()..].chars().take_while(|c| c.is_ascii_digit()).collect();
            std::thread::spawn(move || {
                let _ = std::io::copy(&mut err, &mut std::io::sink());
            });
            return digits.parse().expect("a port");
        }
        said.push_str(&line);
    }
}

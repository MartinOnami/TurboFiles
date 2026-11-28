//! Interactive SSH terminal: a PTY shell on its own SSH connection. The login
//! comes from an open SFTP session, a saved site (secrets read from the keychain
//! here, never from the UI), or a quick-connect form. One I/O thread per
//! terminal owns the non-blocking channel; the UI sends it commands through a
//! queue and receives output on an IPC channel.

use std::io::{ErrorKind, Read, Write};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use serde::Deserialize;
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::State;
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::models::{ConnectionRequest, Protocol, ProxyConfig};
use crate::state::AppState;

/// Where a terminal gets its SSH login from.
#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TermTarget {
    /// The server behind an open SFTP session (reuses its in-memory login).
    Session { session_id: String },
    /// A saved site, without opening a file session.
    Site {
        site_id: String,
        /// One-shot password when the site has none stored.
        password: Option<String>,
        proxy: Option<ProxyConfig>,
        use_agent: Option<bool>,
        timeout_secs: Option<u64>,
    },
    /// A login typed into the quick-connect bar.
    Direct { req: Box<ConnectionRequest> },
}

fn target_request(state: &AppState, target: TermTarget) -> Result<ConnectionRequest> {
    Ok(match target {
        TermTarget::Session { session_id } => state
            .pool(&session_id)
            .ok_or(Error::SessionNotFound(session_id))?
            .request()
            .clone(),
        TermTarget::Site {
            site_id,
            password,
            proxy,
            use_agent,
            timeout_secs,
        } => {
            let site = state
                .sites
                .get(&site_id)?
                .ok_or_else(|| Error::Invalid(format!("site {site_id} not found")))?;
            let (password, private_key, passphrase) =
                super::connection::site_secrets(&site, password)?;
            ConnectionRequest {
                protocol: site.protocol,
                port: site.port,
                logon_type: site.logon_type,
                // A site flagged "bypass proxy" connects directly.
                proxy: proxy.filter(|_| site.bypass_proxy != Some(true)),
                host: site.host,
                username: site.username,
                password,
                private_key,
                passphrase,
                use_agent,
                timeout_secs,
                ..Default::default()
            }
        }
        TermTarget::Direct { req } => *req,
    })
}

/// Messages from the UI to a terminal's I/O thread.
pub enum TermCmd {
    Input(Vec<u8>),
    Resize(u32, u32),
    Close,
}

/// libssh2's "would block" code; a resize that hits it is retried next tick.
const LIBSSH2_ERROR_EAGAIN: i32 = -37;

/// The terminal's SSH request: the session's resolved request with the host key
/// pinned to the one remembered at connect time.
fn shell_request(
    mut req: ConnectionRequest,
    known_host_key: Option<String>,
) -> Result<ConnectionRequest> {
    if req.protocol != Protocol::Sftp {
        return Err(Error::Invalid(
            "a terminal needs an SFTP (SSH) connection".into(),
        ));
    }
    if known_host_key.is_some() {
        req.known_host_key = known_host_key;
    }
    Ok(req)
}

/// Open a terminal on an SSH server. Shell output streams to `on_data` as raw
/// bytes; a final JSON `"exit"` message marks the end.
#[tauri::command]
pub async fn terminal_open(
    target: TermTarget,
    cols: u32,
    rows: u32,
    on_data: Channel,
    state: State<'_, AppState>,
) -> Result<String> {
    let req = target_request(&state, target)?;
    let hostport = format!("{}:{}", req.host, req.port);
    let known = state.sites.known_host(&hostport)?;
    let req = shell_request(req, known.clone())?;
    let (session, channel, fingerprint) = tauri::async_runtime::spawn_blocking(move || {
        crate::protocols::open_shell(&req, cols, rows)
    })
    .await
    .map_err(|e| Error::Connection(e.to_string()))??;
    // Trust-on-first-use, as for file sessions: remember a host we hadn't seen.
    if known.is_none() {
        let _ = state.sites.set_known_host(&hostport, &fingerprint);
    }

    let id = Uuid::new_v4().to_string();
    let (tx, rx) = mpsc::channel();
    state.terminals.lock().insert(id.clone(), tx);
    std::thread::spawn(move || pump(session, channel, rx, on_data));
    Ok(id)
}

/// Send keystrokes (as typed, UTF-8) to the shell.
#[tauri::command]
pub fn terminal_write(id: String, data: String, state: State<'_, AppState>) -> Result<()> {
    send(&state, &id, TermCmd::Input(data.into_bytes()))
}

/// Tell the remote PTY the terminal's new size.
#[tauri::command]
pub fn terminal_resize(id: String, cols: u32, rows: u32, state: State<'_, AppState>) -> Result<()> {
    send(&state, &id, TermCmd::Resize(cols, rows))
}

/// Close the shell and its SSH connection. Unknown ids are ignored.
#[tauri::command]
pub fn terminal_close(id: String, state: State<'_, AppState>) -> Result<()> {
    if let Some(tx) = state.terminals.lock().remove(&id) {
        let _ = tx.send(TermCmd::Close);
    }
    Ok(())
}

fn send(state: &AppState, id: &str, cmd: TermCmd) -> Result<()> {
    let terms = state.terminals.lock();
    let tx = terms
        .get(id)
        .ok_or_else(|| Error::Invalid(format!("terminal {id} not found")))?;
    // The thread may have just exited; the UI learns that from the "exit" message.
    let _ = tx.send(cmd);
    Ok(())
}

/// The I/O loop: forward shell output, apply queued input and resizes, and send
/// SSH keep-alives until the shell exits or the UI closes the terminal.
// ponytail: 10 ms idle poll; switch to socket readiness (poll(2)) if idle CPU matters.
fn pump(session: ssh2::Session, mut ch: ssh2::Channel, rx: Receiver<TermCmd>, out: Channel) {
    let mut buf = vec![0u8; 32 * 1024];
    let mut input: Vec<u8> = Vec::new();
    let mut resize: Option<(u32, u32)> = None;
    'io: loop {
        let mut busy = false;
        match ch.read(&mut buf) {
            Ok(n) if n > 0 => {
                busy = true;
                if out
                    .send(InvokeResponseBody::Raw(buf[..n].to_vec()))
                    .is_err()
                {
                    break;
                }
            }
            Ok(_) => {
                if ch.eof() {
                    break;
                }
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                if ch.eof() {
                    break;
                }
            }
            Err(_) => break,
        }
        loop {
            match rx.try_recv() {
                Ok(TermCmd::Input(b)) => input.extend(b),
                Ok(TermCmd::Resize(c, r)) => resize = Some((c, r)),
                Ok(TermCmd::Close) | Err(TryRecvError::Disconnected) => break 'io,
                Err(TryRecvError::Empty) => break,
            }
        }
        if !input.is_empty() {
            match ch.write(&input) {
                Ok(n) => {
                    input.drain(..n);
                    busy = true;
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                Err(_) => break,
            }
        }
        if let Some((c, r)) = resize {
            match ch.request_pty_size(c, r, None, None) {
                Err(e) if e.code() == ssh2::ErrorCode::Session(LIBSSH2_ERROR_EAGAIN) => {}
                _ => resize = None,
            }
        }
        let _ = session.keepalive_send();
        if !busy {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    let _ = ch.close();
    let _ = out.send(InvokeResponseBody::Json("\"exit\"".into()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(protocol: &str) -> ConnectionRequest {
        serde_json::from_value(serde_json::json!({
            "protocol": protocol, "host": "h", "port": 22, "username": "u"
        }))
        .unwrap()
    }

    #[test]
    fn target_wire_format_is_camel_case() {
        let t: TermTarget = serde_json::from_value(serde_json::json!({
            "kind": "site", "siteId": "s1", "useAgent": true, "timeoutSecs": 9
        }))
        .unwrap();
        assert!(matches!(
            t,
            TermTarget::Site { ref site_id, use_agent: Some(true), timeout_secs: Some(9), .. }
                if site_id == "s1"
        ));
        let t: TermTarget = serde_json::from_value(serde_json::json!({
            "kind": "direct",
            "req": { "protocol": "sftp", "host": "h", "port": 22, "username": "u" }
        }))
        .unwrap();
        assert!(matches!(t, TermTarget::Direct { ref req } if req.host == "h"));
        let t: TermTarget =
            serde_json::from_value(serde_json::json!({ "kind": "session", "sessionId": "x" }))
                .unwrap();
        assert!(matches!(t, TermTarget::Session { ref session_id } if session_id == "x"));
    }

    #[test]
    fn shell_request_needs_ssh_and_pins_known_host_key() {
        assert!(shell_request(req("ftp"), None).is_err());
        let r = shell_request(req("sftp"), Some("SHA256:abc".into())).unwrap();
        assert_eq!(r.known_host_key.as_deref(), Some("SHA256:abc"));
    }

    /// End-to-end against a real server: set TURBOFILES_SSH_TEST_PORT, _USER and
    /// _KEY (private key path) and run `cargo test -- --ignored terminal`.
    #[test]
    #[ignore]
    fn terminal_runs_a_command_and_reports_exit() {
        use std::sync::{Arc, Mutex};
        let env = |k: &str| std::env::var(format!("TURBOFILES_SSH_TEST_{k}")).unwrap();
        let mut r = req("sftp");
        r.host = "127.0.0.1".into();
        r.port = env("PORT").parse().unwrap();
        r.username = env("USER");
        r.logon_type = crate::models::LogonType::Key;
        r.private_key = Some(std::fs::read_to_string(env("KEY")).unwrap());

        let (session, channel, _) = crate::protocols::open_shell(&r, 80, 24).unwrap();
        let got = Arc::new(Mutex::new((Vec::<u8>::new(), false)));
        let sink = got.clone();
        let out: Channel = Channel::new(move |body| {
            let mut g = sink.lock().unwrap();
            match body {
                InvokeResponseBody::Raw(b) => g.0.extend(b),
                InvokeResponseBody::Json(_) => g.1 = true,
            }
            Ok(())
        });
        let (tx, rx) = mpsc::channel();
        let io = std::thread::spawn(move || pump(session, channel, rx, out));
        tx.send(TermCmd::Resize(100, 30)).unwrap();
        tx.send(TermCmd::Input(b"echo turbo-$((40+2)); exit\n".to_vec()))
            .unwrap();
        io.join().unwrap();
        let g = got.lock().unwrap();
        assert!(String::from_utf8_lossy(&g.0).contains("turbo-42"));
        assert!(g.1, "exit message sent");
    }
}

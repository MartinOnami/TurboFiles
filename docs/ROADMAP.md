# Roadmap

Milestones toward practical FileZilla parity with a modern UI, plus a built-in
SSH client. Each is bounded so it can be implemented, tested, and shipped
independently (and is agent-friendly - see DEVELOPMENT.md "Working in a loop").

Last reviewed 2026-11-28.

| # | Milestone | Status |
| - | --------- | ------ |
| 1 | App shell + dual-pane UI + theming | ✅ Done |
| 2 | Local file browser (Rust-backed) | ✅ Done |
| 3 | Site Manager (SQLite) + keychain secrets | ✅ Done |
| 4 | SFTP connect / list / upload / download | ✅ Done |
| 5 | Transfer queue with progress events | ✅ Done |
| 6 | FTP / FTPS support | ✅ Done (explicit + implicit TLS, active/passive, Unix/Windows/VMS listings, file ops) |
| 7 | Pause / resume / cancel mid-stream | ✅ Done |
| 8 | Multi-tab sessions | ✅ Done |
| 9 | Drag & drop transfers | ✅ Done (between panes and from the OS) |
| 10 | Resume interrupted transfers (offset restart) | ✅ Done |
| 11 | Recursive folder upload/download + sync | ✅ Done (recursive transfers, directory comparison, synchronized browsing) |
| 12 | Import FileZilla `sitemanager.xml` | ✅ Done |
| 13 | Speed limiting / connection pooling | ✅ Done |
| 14 | Packaging, signing & auto-update for all 3 OSes | 🟡 Installers + signed in-app updates ship; Apple/Windows code signing not set up yet |
| 15 | Agentic AI assistant (bring your own key) | ✅ Done |
| 16 | SSH terminal (Termius-style) | 🟡 In progress - see below |
| 17 | Remaining FileZilla parity (74% today) | 🟡 In progress - see [FEATURE_PARITY.md](FEATURE_PARITY.md) |

## 16. SSH terminal

Done:
- Shell on any SFTP server, from a connected tab or standalone (no file session)
- Launch from a saved site, or from a typed login in the quick-connect bar (Save
  stores the login; secrets go to the OS keychain)
- Same auth, proxy and host-key trust-on-first-use as file sessions
- Plain-English Ask bar: writes the command at the prompt, runs only on Enter
- Save the session output (including scrollback) to a text file

Next, in suggested order:
1. Snippets: saved commands you can run on any host
2. Port forwarding (local / remote tunnels)
3. Split panes and broadcast input to several hosts
4. SSH-only hosts (port 22 servers that disable SFTP) in the Site Manager

## 17. FileZilla parity

Done in this milestone: file permissions (chmod, recursive), create empty file,
copy URL, duplicate site, FTP/FTPS delete/rename/create-folder, recursive remote
folder delete.

Next up:
1. Multi-select with batch transfer / delete
2. Persist the pending queue across restarts; action after queue completes
3. Site Manager folders and export; quickconnect history
4. Remote search, custom FTP command

Legend: ✅ done · 🟡 in progress/partial · ⬜ planned

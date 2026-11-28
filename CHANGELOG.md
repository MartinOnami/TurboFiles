# Changelog

All notable changes to TurboFiles are documented here.
This project adheres to [Semantic Versioning](https://semver.org) and [Keep a Changelog](https://keepachangelog.com).

## [Unreleased]
### Added
- SSH terminal: open a shell on its own, without a file session. Hover an SFTP
  site in the Site Manager and click the terminal icon (or right-click > Open
  SSH terminal), or type a login in the quick-connect bar and click SSH (Save
  stores the login, with the password in the OS keychain). Each shell gets its
  own tab. On a connected file tab, the terminal icon switches between files
  and a shell. Auth, proxy and host-key checks match file sessions.
- Plain-English commands: type a request in the terminal's Ask bar ("show the
  10 biggest files in /var/www") and the assistant's model writes the command at
  the prompt. Nothing runs until you press Enter.
- File permissions: right-click a remote file or folder > File permissions to
  change its mode with a read/write/execute grid or a number (e.g. 755). For
  folders, recurse into subdirectories and apply to files, folders, or both.
- Create new file (local and remote panes), Copy URL to clipboard (remote), and
  Duplicate in the Site Manager's right-click menu (copies the saved password).
- Terminal: save the session output, including scrollback, to a text file.
- What's new: the welcome tour now walks through the SSH terminal and the
  file-management fixes. Replay it any time from the sparkle icon at the bottom
  of the sidebar.

### Fixed
- FTP/FTPS: delete, rename and create-folder now work (they previously failed with
  "not supported by this protocol"). This also fixes recursive folder uploads into
  new FTP directories.
- Deleting a non-empty remote folder now removes it with its contents, matching
  FileZilla and local deletes. Symlinks are removed, never followed.
- Failed delete/rename/create-folder actions are reported in the message log
  instead of failing silently.

### Security
- Development tooling updated (vite, vitest, typescript-eslint) to clear every
  npm audit advisory. The shipped app was not affected.

## [0.1.7] - 2026-07-14
### Changed
- Rebrand: the maintainer/publisher is now GoWP (was xFusion), and the product
  domain and contact addresses use gowp.com (security@gowp.com, conduct@gowp.com).
- App identity: the bundle identifier is now com.gowp.turbofiles (was
  io.xfusion.turbofiles). A one-time, automatic migration on first launch carries
  your saved sites, transfer/log history, and keychain secrets forward, so you do
  not lose data or have to re-enter passwords.

## [0.1.6] - 2026-06-26
### Changed
- Transfer queue / Logs: the bottom panels are now ephemeral - they show only the
  live session and clear on disconnect. The Logs and Transfer-queue top tabs read
  the persistent history (kept across disconnects). Newest entries show first.
- Remote browsing: opening a folder shows a spinner on that folder's row (not the
  whole pane), and every action is logged (opened folder, created/renamed/deleted,
  queued and finished uploads/downloads, edited) so the Logs read like an activity
  trail. The Logs and Transfer queue list newest entries first.
- Assistant: a settings gear in the header opens Settings -> Assistant directly
  (reachable even when a configured model fails to respond).
### Added
- File editing: when a file you opened from the remote is saved, TurboFiles now
  asks to confirm uploading the new version back to the server (like FileZilla),
  then queues the upload (with progress and retry) instead of uploading silently.
  A new "Confirm before uploading edits" toggle in Settings -> File editing
  controls it (on by default; turn off for silent auto-upload).
- Assistant: a redesigned welcome screen, plus chat history - start a new chat
  and revisit past conversations from the panel header (kept on this device).
- Assistant: a cleaner header and a full, searchable History view (search past
  chats by title or message text) in place of the cramped dropdown.
- Assistant: reading/opening a file now shows a compact, openable file card
  (Open / Open with) instead of pasting the whole file into the chat.
- Assistant: more compact reasoning ("Worked through N steps") and file cards;
  a clearer "set up a model" screen when no model is configured; clicking the
  model name opens Settings -> Assistant directly.
- File lists: columns (Modified / Permissions / Owner) now hide based on the
  pane's own width, so filenames stay readable when the assistant panel is open.
- Assistant: opening a remote folder now matches names case- and separator-
  insensitively, so "Support Custom" opens "support-custom" on the first try.
- File editing: opening a file that is already being edited now asks whether to
  reopen the local copy or discard it and download a fresh one (like FileZilla).
### Fixed
- File editing: re-uploaded edits now appear in the transfer queue with their
  correct name and remote path (the queued transfer was not registered, so it
  showed as a blank row).
- File editing: edits are detected by content, not just modification time, so
  opening or closing a file without changing it no longer triggers an upload.
  Each opened file also uses a unique temp file (per remote path) and a single
  watcher, so re-opening a file, or editing two files that share a name, no
  longer causes repeated prompts or uploads to the wrong remote path / filename.
- Assistant: `connect_site` no longer fails with "site not found" right after the
  assistant creates a site with `add_site`. The connect handler now reads the
  live site list instead of a stale render snapshot.

## [0.1.5] - 2026-06-20
### Changed
- Updater: after an update is downloaded and installed, TurboFiles now asks
  whether to "Restart now" or do it "Later" instead of relaunching on its own.
  If you choose Later, the update applies the next time you restart.

## [0.1.4] - 2026-06-20
### Fixed
- Site Manager: the top-bar "+" -> "New connection..." action now opens the
  new-site editor instead of just clearing the active tab.
### Changed
- Site Manager: the FileZilla import button now uses a cloud-upload icon.

## [0.1.3] - 2026-06-18
### Changed
- Settings → Changelog is now a collapsible accordion (the current release is
  expanded) so the history is easy to scan without clutter.
### Fixed
- Simplified the macOS `.dmg` installer window (removed the custom background).

## [0.1.2] - 2026-06-18
### Added
- Update in-app: the "Update available" button and Settings → About now download,
  install, and relaunch the new version from inside the app (cryptographically
  signed updates) instead of opening the browser.

## [0.1.1] - 2026-06-18
### Added
- Ask TurboFiles: optional BYOK assistant (Anthropic / OpenAI-compatible; key in the
  OS keychain, proxied through Rust). Navigates panes, reads logs/listings/transfers,
  and performs moves/deletes/renames/uploads after per-action approval.
- Assistant providers: Anthropic, OpenAI, DeepSeek, Moonshot, Groq, OpenRouter,
  Ollama, LM Studio, and custom OpenAI-compatible - with a model dropdown
  auto-populated from each provider (local/keyless servers supported).
- Assistant site actions: add, delete, connect, disconnect, and list saved sites by
  name; attach files in chat; and run a heuristic WordPress security audit.
- In-app update check: an "Update available" button when a newer GitHub release
  exists, plus Settings → About ("Check for updates") and Settings → Changelog.
- FTPS configurable minimum TLS version; SFTP zlib compression and SSH-agent auth.
- FTP keep-alive, transfer type (Auto/ASCII/Binary), and listing parsers that
  auto-detect Unix, Windows/DOS (IIS), and OpenVMS formats.
- Concurrent transfers per session with a global max and per-site limit, SFTP space
  preallocation, illegal-filename filtering, and speed-limit burst tolerance.
- Site Manager: per-site server time offset, filename-charset preference, bypass-proxy.
- Open a remote file in an external editor and auto re-upload on each save.
- Proxy: SOCKS4 alongside SOCKS5/HTTP CONNECT, plus legacy "USER user@host" FTP proxy.
- Interface: date/time format, message-log position, startup behaviour,
  prevent-system-sleep during transfers, column-click sorting, and F5 force-refresh.
- i18n scaffolding (English/Spanish) and a three-step first-run onboarding flow.

### Changed
- "Open With…": choose the app per file type; the choice is remembered.

### Fixed
- Saved sites with no stored password now prompt (optionally remembering in the
  keychain) and retry on auth failure instead of failing outright.
- connect_site reports the real outcome (auth/cert/host-key/cancelled).
- Clicking an already-connected site focuses its tab instead of duplicating it.

### Security
- Reject path-traversal / absolute-path names in server listings during downloads.
- FTPS "minimum TLS 1.3" fails with a clear error instead of silently using 1.2.
- Transfers run under `catch_unwind`; pooled connections close on disconnect.
- Assistant hardened against prompt injection: untrusted tool/file data, validated
  tool arguments, confirmation-gated writes, and an http(s)-only LLM proxy.

## [0.1.0] - 2026-06-13
### Features
- Initial scaffold: Tauri 2 + React 18 + TypeScript + Rust backend.
- FileZilla-style dual-pane UI with dark and light themes.
- SFTP connect / list / upload / download (MVP).
- FTP and FTPS protocol adapters (initial implementation).
- Transfer queue with live progress events streamed from Rust.
- SQLite-backed Site Manager; secrets stored in the OS keychain.

### CI/CD
- GitHub Actions for lint, test, security audit, and multi-OS release bundling.
- Dockerised dev environment and docker-compose test servers.

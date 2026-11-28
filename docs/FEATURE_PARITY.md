# Feature Parity vs FileZilla

Summary of TurboFiles against the FileZilla Client (not FileZilla Pro). The
item-by-item list is [FILEZILLA_PARITY_CHECKLIST.md](FILEZILLA_PARITY_CHECKLIST.md);
update both with every PR that changes capabilities.

**Status (2026-11-28): 74 of 100 items done (74%), 5 partial, 21 open.**

| Area | Done | Partial | Open |
| --- | --- | --- | --- |
| Connection & protocols | 18 | 1 | 4 |
| Site Manager | 6 | 1 | 3 |
| Transfers | 14 | 0 | 3 |
| Interface | 19 | 1 | 6 |
| File operations | 4 | 0 | 2 |
| File editing | 3 | 0 | 0 |
| Charset | 0 | 1 | 0 |
| Security & storage | 6 | 0 | 1 |
| Misc | 4 | 1 | 2 |

## Biggest open gaps (suggested order)
1. Multi-select with batch transfer / delete
2. Persist the pending queue across restarts; action after queue completes
3. Site Manager folders and export; quickconnect history
4. Remote search, custom FTP command
5. Keyboard shortcuts, directory tree views, status-bar selection size
6. Rule-based filename filters, hide identical files in comparison

## Blocked by dependencies
- FTP active-mode IP / port range and SITE/OPEN-style FTP proxies: `suppaftp`
  has no hook for either.
- Custom filename codepages: `ssh2` and `suppaftp` decode as UTF-8 only.

## Where TurboFiles goes beyond FileZilla
- Secrets in the OS keychain (FileZilla stores them in plaintext unless a master
  password is set).
- SFTP host-key trust-on-first-use with mismatch blocking.
- Agentic AI assistant (bring your own key).
- Built-in SSH terminal on SFTP sessions (FileZilla has none).
- Dark / light theme, signed in-app updates.

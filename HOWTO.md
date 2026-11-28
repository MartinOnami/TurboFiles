# TurboFiles - How-To Guide

This guide walks you through everyday tasks in TurboFiles. No prior FileZilla
experience needed.

## 1. Install & launch

Download the installer for your platform from the
[Releases](https://github.com/MartinOnami/TurboFiles/releases) page, or build it
yourself (see the [README](README.md)). Launch **TurboFiles** like any desktop app.

## 2. Connect to a server

The connection bar runs across the top of the window.

1. **Protocol** - pick `SFTP`, `FTP`, or `FTPS`. The port auto-fills (22 for SFTP,
   21 for FTP/FTPS); change it if your server differs.
2. **Host** - e.g. `sftp.example.com`.
3. **Username** and **Password**. For SFTP key auth, leave the password blank and
   save a site with a private key (see §5).
4. Click **Connect**.

When connected, the right-hand **Remote site** pane fills with the server's files
and the status bar shows a green lock.

## 3. Browse files

- The **left pane** is your computer (Local site); the **right pane** is the
  server (Remote site).
- **Double-click a folder** to open it. Use the **▲** button or the `..` row to go
  up a level.
- Each pane's footer shows how many folders and files are listed and their total
  size.
- **Right-click** a file or folder for more: rename, delete, create a folder or
  an empty file, copy a file's URL, and (on the server) **File permissions** to
  change who can read, write or run it.

## 4. Transfer files

- **Upload:** double-click a file in the Local pane, or select it and press the
  **→** arrow.
- **Download:** double-click a file in the Remote pane, or press the **←** arrow.
- Watch progress in the **Transfer Queue** at the bottom: percentage, speed, and
  size. Use the **pause/resume** and **cancel** buttons per row.

## 5. Save a site (Site Manager)

Saving a site stores its settings so you can reconnect in one click. Your
**password is stored securely in your operating system's keychain** (macOS
Keychain, Windows Credential Manager, or the Linux Secret Service) - never in
plain text and never in the app's database.

Saved sites appear in the left **Site Manager** sidebar.

## 6. Open an SSH terminal (new)

- **Saved site:** hover an **SFTP** site in the Site Manager and click its
  **terminal icon** (or right-click it and choose **Open SSH terminal**).
- **New login:** in the quick-connect bar choose SFTP, enter host, port,
  username and password, then click **SSH**. Click **Save** to keep the login
  (the password goes to your OS keychain).

Each shell opens in its own tab, with no file panes. Type `exit` or close the
tab to end it. On a connected file tab, the terminal icon switches between your
files and a shell on the same server.

**Plain English:** type what you want in the **Ask** bar under the terminal, for
example "show the 10 biggest files in /var/www". TurboFiles writes the command
at the prompt so you can check or edit it, then you press **Enter** to run it.
This uses the model you set up in **Settings > Assistant**.

To see a walkthrough of new features, click the **sparkle icon** (What's new) at
the bottom of the Site Manager sidebar.

## 7. Switch theme

Click the **sun/moon** icon in the top-right to toggle **light / dark** mode.
TurboFiles remembers your choice and otherwise follows your system setting.

## 8. Read the logs

The **Logs** tab (next to Transfer Queue) shows a timestamped record of
connections, listings, and transfers - useful when something doesn't work.

## Troubleshooting

| Symptom | Try this |
| --- | --- |
| "Authentication failed" | Re-check username/password; for SFTP keys confirm the key and passphrase. |
| Connection times out | Verify host/port and that the server is reachable / not firewalled. |
| FTPS certificate error | The server's TLS certificate may be self-signed or expired. |
| Listing looks wrong on FTP | Some servers use non-Unix `LIST` formats; see FEATURE_PARITY.md. |

Still stuck? Open an issue with the relevant log lines (redact any secrets).

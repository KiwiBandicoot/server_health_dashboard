```yaml
Server Health Dashboard:

A Tauri desktop dashboard that displays health metrics for the computer running
the app. It currently monitors the local computer; remote server monitoring is
not implemented yet, but soon! Maybe?

Features:

- CPU usage and memory usage
- Disk space available and total for each mounted disk
- Hostname and operating system version
- System uptime and dashboard app uptime
- Metrics refreshed once per second

The frontend requests metrics through a Tauri command. The app does not expose
an HTTP server or JSON API.

Prerequisites

- Rust and Cargo
- Node.js and npm
- The Tauri CLI and any platform-specific Tauri build prerequisites

Run in development:

Install the frontend dependencies:

```shell
cd ui
npm install
```
```yaml
Start the desktop app:
```
```shell
cd ../src-tauri
cargo tauri dev
```

```yaml
Build! --> From `src-tauri`, build the production app and its platform-specific bundle:
```
```shell
cargo tauri build
```
```yaml
The production frontend is built from `ui` and packaged with the Tauri app.

```

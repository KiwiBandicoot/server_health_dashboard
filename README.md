```yaml
project:
  name: Server Health Dashboard
  description: >-
    A lightweight, single-binary web dashboard built in Rust for monitoring
    real-time server telemetry but actually just monitors my PC. Powered by
    axum, tokio, and sysinfo, it serves both a JSON API and a live browser UI.

features:
  - name: Live Telemetry
    details: Tracks CPU usage, memory consumption, and disk storage.
  - name: Dual Uptime
    details: Displays both host OS uptime and dashboard process uptime.
  - name: Self-Contained
    details: >-
      Embeds the frontend into the compiled binary in release builds while
      supporting instant HTML reloads during development.

quick_start:
  prerequisites:
    - Rust with Cargo
    - Tauri 2 CLI
    - Node.js with npm
  commands:
    install_frontend:
      shell: cd ui
      then: npm install
    development:
      shell: cd src-tauri
      then: cargo tauri dev
    production:
      shell: cd src-tauri
      then: cargo tauri build
  application:
    delivery: desktop_window

```

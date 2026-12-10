```yaml
document:
  title: Server Health Dashboard Design Decisions
  format: yaml because its pretty
  status: current
  scope: Current implementation in the Tauri application workspace
  last_reviewed: 2026-12-10

Version 0.1.4:
  decision: pivot to Tauri so as to run this in a desktop application rather than localhost.
  features: Architectual re-organization of my file structure to make tauri work. Seperating 
            index into its own front end file while nesting my src rust files into a general
            back end folder.
  outcome: Success upon initial trial. index.html was successfully nested and visually unchanged.

Version 0.1.3:
  decision/feature: implement time in hours, minutes seconds rather than just hours. This lead to 
            making duel uptime also being recorded of the server and os.
  outcome: two new ui features of os uptime and server uptime. Looks neat.

Version 0.1.2:
  decision: Get proof of concept running in localhost to see if I could do it.
  features: Basic uptime metrics to record the server, which really was just my PC.
  outcome: it functions in localhost.

Version 0.1.1 & Version 0.1.0: Generic initial rust cargo build.
```

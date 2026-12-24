# [Twin Tides](https://bboxy450.github.io/bboxy450-twin-tides/)

Hit both bridges with one tap. Tap again to jump between tides, even in midair. Follow the crab that catches the coconut. Its gold tooth repairs the bridge. Make four crossings for a star. Space and Enter also work. Tap the corner arrow or press R to reset. Close the tab to stop.

The same gold tooth leaves both bridges. One loses support and a crab rushes to catch the coconut. The other retains stale support. The stale bridge lets a ghost through but cannot earn a star. Each round samples a bit of the start-time mix to decide which tide retains stale support. Four blind binary guesses can still win. The star is a game reward, never proof of understanding.

## Check

Run `make verify` with Rust and wasm32-unknown-unknown, Node 22+, Chrome (set CHROME outside macOS), Python 3.11+, curl and Java 17. Serve the root over HTTP after `make build`. The single cartridge uses Lanternkit’s WebGL2 host. No remote game services.

The Rust tests exercise movement. check.mjs probes the compiled cartridge and smoke.mjs plays in isolated Chrome. The Yarn model compares reachable states, transitions and verdicts with pinned TLC. Stale retains the span after a strike. Idle permits a fallen coconut to wait forever without a fair rescue. Neither model checks artwork or human understanding. See verification/coverage.toml and [credits](ATTRIBUTION.md).

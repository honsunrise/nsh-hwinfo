# nsh-hwinfo Examples

Standalone cross-platform [Native Shell (NSH)](https://nsh.dev) (`0.11.1`) TSX example application demonstrating common and platform-specific hardware telemetry across Desktop (`macOS`, `Windows`, `Linux`), Mobile (`iOS`, `Android`), and `Web`.

| Example | Features Demonstrated | Capabilities |
| --- | --- | --- |
| [`hwinfo-dashboard`](./hwinfo-dashboard) | Responsive desktop sidebar / mobile compact layout (`windowSize`), KPI utilization meters, live search filter, 2s auto-refresh toggle, full `HwInfo.snapshot()` coverage (Overview, CPU & Memory, Storage & GPU, Network & Bus, Power & Sensors), dedicated `Platform Ext` views for all 6 platforms (`linux`, `macos`, `windows`, `ios`, `android`, `web`), and Diagnostics Summary / Raw JSON preview | `windows`, `application` |

## Running the Example

```sh
devenv shell -- nsh run examples/hwinfo-dashboard
```

## Automated Headless Verification

Verified end-to-end across Linux, macOS, and Windows CI by `tests/examples_e2e.rs` via `nsh-testing`:

```sh
devenv shell -- cargo test --locked --test examples_e2e
```

import { expect, open, test } from "nsh/test";

test("renders responsive all-platform hardware inspector across all sections", async () => {
  const app = await open("./App.tsx", { platform: "linux", width: 1024, height: 720 });

  await app.waitUntil(() => app.texts().some((line) => line.startsWith("Sample #1 ·")), {
    timeout: 10000,
  });
  expect(app.texts().some((line) => line === "Hardware Inspector")).toBe(true);
  expect(app.texts().some((line) => line === "TELEMETRY")).toBe(true);
  expect(app.texts().some((line) => line === "System & Firmware")).toBe(true);

  await app.press("CPU & Memory");
  await app.waitFor("text:Processor Telemetry");
  expect(app.texts().some((line) => line === "RAM & Swap")).toBe(true);

  await app.press("Storage & GPU");
  await app.waitUntil(() => app.texts().some((line) => line.startsWith("Mounted Volumes (")), {
    timeout: 5000,
  });
  expect(app.texts().some((line) => line.startsWith("Graphics Adapters ("))).toBe(true);
  const hadVolumesInitially = !app.texts().some((line) => line === "No matching storage volumes reported.");

  await app.type("id:filter-input", "__no_match_token__");
  await app.waitFor("text:No matching storage volumes reported.");
  await app.press("Clear");
  if (hadVolumesInitially) {
    await app.waitUntil(
      () => !app.texts().some((line) => line === "No matching storage volumes reported."),
      { timeout: 5000 },
    );
  }

  await app.press("Network & Bus");
  await app.waitUntil(() => app.texts().some((line) => line.startsWith("Network Interfaces (")), {
    timeout: 5000,
  });

  await app.press("Power & Sensors");
  await app.waitFor("text:Power & Batteries");
  expect(app.texts().some((line) => line.startsWith("Thermal Sensors ("))).toBe(true);

  await app.press("Platform Ext");
  await app.waitUntil(
    () =>
      app
        .texts()
        .some(
          (line) =>
            line.includes("Native Extension") ||
            line.includes("Web / WebAssembly Extension") ||
            line.startsWith("Platform Extension:"),
        ),
    { timeout: 5000 },
  );

  await app.press("Diagnostics");
  await app.waitFor("text:Diagnostics Report");
  await app.waitUntil(
    () => app.texts().some((line) => line.includes("=== nsh-hwinfo Diagnostics Report")),
    { timeout: 5000 },
  );

  await app.press("Raw JSON");
  await app.waitUntil(() => app.texts().some((line) => line.includes('"platform":')), {
    timeout: 5000,
  });

  await app.press("Summary");
  await app.waitUntil(
    () => app.texts().some((line) => line.includes("=== nsh-hwinfo Diagnostics Report")),
    { timeout: 5000 },
  );

  await app.press("Auto: OFF");
  await app.waitFor("text:Auto: ON (2s)");
  await app.press("Auto: ON (2s)");
  await app.waitFor("text:Auto: OFF");

  await app.press("Refresh");
  await app.waitUntil(() => app.texts().some((line) => line.startsWith("Sample #2 ·")), {
    timeout: 10000,
  });
});

test("adapts navigation layout on mobile and web viewports", async () => {
  const mobile = await open("./App.tsx", { platform: "ios", width: 390, height: 844 });
  await mobile.waitUntil(() => mobile.texts().some((line) => line.startsWith("Sample #1 ·")), {
    timeout: 10000,
  });
  expect(mobile.texts().some((line) => line === "TELEMETRY")).toBe(false);
  expect(mobile.texts().some((line) => line.includes("NSH host runtime: ios"))).toBe(true);
  await mobile.press("Platform Ext");
  await mobile.waitUntil(
    () =>
      mobile
        .texts()
        .some(
          (line) =>
            line.includes("Native Extension") ||
            line.includes("Web / WebAssembly Extension") ||
            line.startsWith("Platform Extension:"),
        ),
    { timeout: 5000 },
  );

  const web = await open("./App.tsx", { platform: "web", width: 1100, height: 760 });
  await web.waitUntil(() => web.texts().some((line) => line.startsWith("Sample #1 ·")), {
    timeout: 10000,
  });
  expect(web.texts().some((line) => line === "TELEMETRY")).toBe(true);
  expect(web.texts().some((line) => line.includes("NSH host runtime: web"))).toBe(true);
});

import { expect, open, test } from "nsh/test";

test("renders Liquid Glass docs hero and all 21 component tiles", async () => {
  const app = await open(".", {
    viewport: { width: 1440, height: 900 },
    colorScheme: "light",
    reduceMotion: true,
  });

  await app.waitFor("Introduction");
  const texts = app.texts();
  for (const required of [
    "Get started",
    "Introduction",
    "Copy page",
    "Markdown",
    "Play",
    "Button",
    "Action Button",
    "Tabs",
    "Badge",
    "Slide to Confirm",
    "Card",
    "Slider",
    "Switch",
    "Checkbox",
    "Select",
    "Button Group",
    "Dropdown Menu",
    "Popover",
    "Menu",
    "Search",
    "Input",
    "Dialog",
    "Accordion",
    "Toast",
    "Date Reel",
    "Sweep",
    "How it works",
  ]) {
    expect(texts).toContain(required);
  }
});

test("opens and closes Markdown preview dialog with body content", async () => {
  const app = await open(".", {
    viewport: { width: 1440, height: 900 },
    colorScheme: "light",
    reduceMotion: true,
  });

  await app.waitFor("Markdown");
  await app.press("Markdown");
  await app.waitFor("introduction.md");
  expect(app.texts().some((t) => t.includes("# Introduction"))).toBe(true);
  await app.back();
  await app.waitFor("introduction.md", { state: "gone" });
});

test("copies page markdown and toggles light/dark theme", async () => {
  const app = await open(".", {
    viewport: { width: 1440, height: 900 },
    colorScheme: "light",
    reduceMotion: true,
  });

  await app.waitFor("Copy page");
  await app.press("Copy page");
  await app.waitFor("Copied");

  await app.press("id:theme-toggle");
  await app.waitFor("Introduction");
});

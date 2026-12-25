---
title: Reference
---

# Reference

Complete reference for the GUIRS library, generated from the source. Every
signature shown here was taken from the code; nothing is aspirational.

GUIRS is an immediate-mode GUI library for Rust: the application declares the
whole interface on every frame through `App::ui`, and the library renders it
and routes input back through `Response` handles.

## Core

- [API overview](api-overview.md) — the crate's public surface, feature flags
  and a quick start.
- [App](app.md) — application lifecycle: `App`, the runner, windows, waking.
- [Context](context.md) — the `Context`/`Ui` pair: frames, focus, settings,
  snapping and damage tracking.
- [Context input](context-input.md) — pointer, text/IME, glide and image state
  on the context.
- [Element](element.md) — the element model behind every widget: kinds,
  paint commands and hit-testing.

## Layout and motion

- [Layout](layout.md) — flow, grids, wrapping, overlays, inertia and
  animation.

## Theming and support

- [Theming](theming.md) — themes, styles, i18n, locales, ids, dates,
  accessibility and keymaps.

## Widgets

- [Basic widgets](widgets-basic.md) — button, checkbox, radio, switch, toggle,
  slider, select, combobox, segmented, number.
- [Text and display widgets](widgets-text.md) — text, text input, time input,
  rich text, calendar, color picker, icon, image, avatar.
- [Containers and navigation](widgets-containers.md) — container, sidebar,
  breadcrumb, tabs, accordion, menus, pagination, steps, table, list, form.
- [Advanced widgets](widgets-advanced.md) — custom widgets, canvas, drag and
  drop, scroll, popups, dialogs, toasts, tree.

## Services

- [Services](services.md) — clipboard, drag-out, text editing, raw input,
  painting, offscreen rendering, file dialogs.

## Platforms

- [Windows backend](platform-windows.md) — windowing, taskbar badge, Direct
  Manipulation gestures, Snap Layouts.
- [Apple backend](platform-apple.md) — macOS and iOS: clipboard, dock, drag
  and drop, title bars, DisplayLink.
- [Linux, Android and web](platform-other.md) — Wayland/X11, D-Bus, Android
  insets, web canvas, shared helpers.

## Working on GUIRS itself

- [Stories and testing](stories-and-testing.md) — the runnable stories and Storybook workshop,
  the integration suite and the doctest harness.

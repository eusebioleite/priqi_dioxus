# Label Studio Overhaul Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Meticulously overhaul `assets/index.html` into a Modern Industrial + Focused Refinement interface, and surgically resolve all forensic bugs (cursor jump, line number desync, template hardcoding, clipboard error, modal accessibility).

**Architecture:** Single-file architecture for `assets/index.html` containing cohesive CSS design tokens, modernized responsive layout structure (Top bar, 3-panel workspace, and full-width bottom Action Deck), state-driven rendering with decoupled textarea inputs, and resilient browser API fallbacks.

**Tech Stack:** HTML5, Modern CSS (Grid, Flexbox, CSS Custom Properties, SVG styling), Vanilla JavaScript (ES6+), Lucide icons (local + CDN fallback).

**Spec:** `docs/superpowers/specs/2026-08-29-label-studio-overhaul-design.md`

## Global Constraints

- Preserve standalone portability: `assets/index.html` must work both opened as a local file and served via HTTP.
- Preserve and support local assets: `resources/lucide.min.js` and `resources/logo_full.png` with fallback to unpkg/Lucide.
- No external runtime dependencies or build steps required to render `assets/index.html`.
- Zero cursor jumping when typing in `#zpl-editor`.
- Line numbers must be 100% in lockstep with the code editor.

---

### Task 1: Complete HTML, CSS, and JS Overhaul of `assets/index.html`

**Files:**
- Modify: `assets/index.html`

**Interfaces:**
- Consumes: `docs/superpowers/specs/2026-08-29-label-studio-overhaul-design.md`
- Produces: Complete, operational, bug-free, overhauled `assets/index.html`

- [ ] **Step 1: Overhaul CSS Design Tokens & Layout**
  - Implement Modern Industrial palette: `--bg: #f4f6f5`, `--card: #ffffff`, `--border: #cfded8`, `--text: #1a2c31`, `--muted: #5e7470`, `--teal-primary: #0aa798`, `--teal-hover: #077d72`, `--console-bg: #0d1724`, `--console-border: #23354c`, `--console-text: #5eead4`.
  - Design tactile buttons with distinct active `:active { transform: translateY(1px); }` and clear focus rings.
  - Implement 3-column responsive workspace grid with clean border dividers.
  - Implement full-width sticky/anchored industrial Action Deck at the bottom with high-contrast printer status, copies stepper, and print action.

- [ ] **Step 2: Overhaul HTML Structure & Modals**
  - Update Top Bar with logo, version tag, and printer telemetry badge.
  - Structure Data Panel with search box, record list, and Add Record button.
  - Structure Editor Panel with toolbar (UTF-8, Reset, Copy), code surface with line numbers and textarea, metadata bar, and dynamic token binding indicator.
  - Structure Templates Panel with visual preview cards and Add Template button.
  - Upgrade Template Modal to include Kind (`Shipping`, `Barcode`, `Product`) and Size selection.
  - Upgrade Record Modal with styled fields.

- [ ] **Step 3: Surgical Bug Fixes in JavaScript**
  - Fix Editor Cursor Jump: On `#zpl-editor` input event, update state, line numbers, and binding preview WITHOUT re-assigning `textarea.value`.
  - Fix Line Number Lockstep: Add `white-space: pre; overflow-x: auto;` to `#zpl-editor` and sync vertical scroll via `lineNumbers.scrollTop = zplEditor.scrollTop`.
  - Fix Template Creation: Read kind and size from modal, generating corresponding visual graphics.
  - Fix Clipboard Copy: Implement fallback using `document.execCommand('copy')` if `navigator.clipboard` is unavailable or throws.
  - Fix Modal Accessibility: Add Escape key listener and backdrop click dismiss.
  - Fix Live Variable Binding: Compute replaced ZPL preview tokens based on currently active record.

- [ ] **Step 4: Verification & Testing**
  - Verify script execution without errors.
  - Verify editor input does not jump cursor.
  - Verify template kind creation and selection.
  - Verify copies stepper bounds (1 - 99).


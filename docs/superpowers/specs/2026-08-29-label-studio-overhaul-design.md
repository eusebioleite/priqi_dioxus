# Priqi Label Studio Design Specification: Modern Industrial + Focused Refinement

**Date:** 2026-08-29  
**Target File:** `assets/index.html`  
**Approach:** Hybrid of Approach 1 (Modern Industrial: tactile, high-contrast, warehouse-ready action deck) and Approach 3 (Focused Refinement: unified design tokens, clean typography hierarchy, robust responsive grid).

---

## 1. Overview & Objectives

`assets/index.html` provides a standalone browser-based label studio for configuring inventory records, authoring and validating Zebra Programming Language (ZPL II) code, managing label templates, and dispatching print jobs to industrial printers.

This overhaul achieves two goals:
1. **Forensic Surgical Bug Remediation**: Eliminates critical UX bugs including editor cursor jumping, line-number desynchronization, template type hardcoding, and clipboard failures.
2. **Visual & Interaction Overhaul**: Upgrades the aesthetic to a Modern Industrial design with high-contrast elements, tactile buttons, clear feedback states, and a dedicated bottom action deck.

---

## 2. Forensic Surgical Bug Audit & Root Cause Analysis

### 2.1. Bug #1: Editor Keystroke Cursor Jump (Critical)
*   **Symptom**: Whenever a user types any character in `#zpl-editor`, the cursor instantly jumps to the end of the text, preventing inline edits or cursor navigation.
*   **Root Cause**: The input event listener triggers `renderEditor()`, which unconditionally performs `zplEditor.value = zpl;`. In DOM Textarea elements, reassigning `.value` forces the selection range to collapse to the end of the text.
*   **Surgical Fix**: Decouple typing from setting `.value`. When the user is actively typing in the textarea, only update internal state `zpl = event.target.value`, line numbers, character counters, and binding previews. Only assign `textarea.value` on external mutations (template selection, reset button, or record binding).

### 2.2. Bug #2: Line Numbers Scrolling & Wrapping Desync (Critical)
*   **Symptom**: When ZPL code exceeds the vertical height of the editor or contains long lines, line numbers do not scroll in lockstep, resulting in misalignment.
*   **Root Cause**: The `#line-numbers` element is a separate `div` without scroll-syncing. `#zpl-editor` soft-wraps by default while line numbers count only newline characters (`\n`).
*   **Surgical Fix**: 
    1. Set `#zpl-editor` to `white-space: pre; overflow-x: auto; word-wrap: normal;` so each code line is strictly 1:1 with its line number.
    2. Attach a synchronized `scroll` event listener: `lineNumbers.scrollTop = zplEditor.scrollTop;`.
    3. Ensure identical `font-family`, `font-size`, `line-height`, and vertical padding on both the line number container and the textarea.

### 2.3. Bug #3: Template Creation Hardcoded to Product (Defect)
*   **Symptom**: Creating a new template always forces `kind: 'product'` and size `3 × 2 in`.
*   **Root Cause**: `addTemplate()` ignores kind and size, hardcoding static properties.
*   **Surgical Fix**: Update `#template-modal` with selectors for Template Kind (`Shipping`, `Barcode`, `Product`) and Dimension Presets (`4 × 6 in`, `2 × 1 in`, `3 × 2 in`). Dynamically generate appropriate graphics based on selected kind.

### 2.4. Bug #4: Clipboard API Crash in Insecure Contexts (Defect)
*   **Symptom**: Clicking "Copy" in `file://` or non-HTTPS network origins fails silently or throws an uncaught Promise rejection.
*   **Root Cause**: Modern browser security restricts `navigator.clipboard` to secure contexts (HTTPS/localhost).
*   **Surgical Fix**: Implement a resilient clipboard handler with a fallback to `document.execCommand('copy')` inside an off-screen temporary textarea.

### 2.5. Bug #5: DOM Churn & Inefficient Re-rendering
*   **Symptom**: Repeated full `innerHTML` overwriting on every selection or search keystroke discards active DOM nodes and focus.
*   **Root Cause**: `renderRecords()` and `renderTemplates()` wipe out all children and re-bind event listeners in loops.
*   **Surgical Fix**: Maintain clean event delegation on parent containers (`#record-list` and `#template-list`), updating active CSS classes rather than rebuilding DOM where appropriate.

### 2.6. Bug #6: Modals Lack Keyboard & Backdrop Accessibility
*   **Symptom**: Users cannot dismiss modals with the Escape key or by clicking the outer backdrop.
*   **Root Cause**: Only `[data-close]` buttons have click listeners.
*   **Surgical Fix**: Add backdrop click detection (`if (e.target === modalBackdrop) closeModal()`) and global `keydown` listener for `Escape`.

---

## 3. Visual Design System: Modern Industrial + Focused Refinement

### 3.1. Design Tokens & Palette
*   **Canvas Background**: High-contrast, clean industrial light gray (`#f4f6f5`) with subtle grid/dot texture.
*   **Surfaces & Panels**: Elevated cards (`#ffffff`) with crisp, defined 1px borders (`#cfded8`), subtle industrial shadows (`0 4px 12px rgba(18, 38, 34, 0.05)`).
*   **Industrial Accent**: Resilient Teal (`#0aa798` primary, `#077d72` active/hover), providing high visibility.
*   **Code Surface**: High-contrast Dark Console (`#0d1724` background, `#23354c` border, `#5eead4` syntax/text, `#47617e` line numbers).
*   **Tactile Elements**: Prominent borders, distinct hover and pressed (`:active`) physical inset states, clear focus rings (`ring-2 ring-teal-500/40`).

### 3.2. Typography & Hierarchy
*   **Headings & Display**: `Space Grotesk`, sans-serif (700 weight, tight letter spacing `-0.03em`).
*   **Interface & Controls**: `Manrope`, sans-serif (500/600/700 weight).
*   **Code, Technical Skus & Metrics**: `DM Mono`, monospace.

### 3.3. Key Layout Components

1.  **Top Bar**:
    *   Left: Logo with crisp contrast, version pill (`v1.1.0-ind`), and workspace title.
    *   Right: System health status badge (`Online · Zebra ZT411 Ready`), high-contrast icon utilities.
2.  **3-Column Responsive Workspace Grid**:
    *   **Column 1 (Data Panel)**: Search box with clear button, records list with high-contrast active indicator (teal left border badge + tinted row), record counter footer, and tactile "Add Record" action.
    *   **Column 2 (Editor Panel)**: ZPL II editor with synchronized line numbers, character/line stats, "Reset" and "Copy" actions, and an enhanced Live Variable Binding bar showing how tokens (`[LOC_NAME]`, `[SKU_CODE]`, `[BATCH]`) resolve against the active record.
    *   **Column 3 (Templates Panel)**: Visual cards with distinct preview badges for Shipping (`4×6"`), Barcode (`2×1"`), and Product (`3×2"`), with delete action and "+ New Template" button.
3.  **Sticky Industrial Action Deck**:
    *   Positioned fixed or anchored at the bottom of the workspace.
    *   **Printer Station Selector**: Selected printer (`Zebra ZT411`), IP/Port, and live connection status.
    *   **Copies Stepper**: Tactile `-` / `+` step buttons with monospaced numerical readout.
    *   **Primary Print Button**: Large, tactile industrial button with count badge and distinct printing state feedback.
4.  **Modals**:
    *   Polished dialogs for Adding Records and Creating Templates (with Kind and Size selectors).

---

## 4. Architectural & Implementation Plan

### 4.1. Single-File Integrity
All styles and scripts remain self-contained within `assets/index.html`, utilizing the local `resources/lucide.min.js` and `resources/logo_full.png` assets while remaining compatible with external CDNs when available.

### 4.2. State Management
```javascript
const state = {
  records: [...],
  templates: [...],
  selectedRecordId: 2,
  selectedTemplateId: 1,
  searchTerm: '',
  zpl: initialZpl,
  copies: 3,
  isPrinting: false,
  notice: 'Ready to print'
};
```
*   Textarea inputs update `state.zpl` directly without resetting DOM cursor.
*   Record selection dynamically re-evaluates token bindings.
*   Modals open/close via centralized helper functions with focus management.

---

## 5. Verification Plan

1.  **Cursor Jump Test**: Type multiple characters in the middle of line 2 in the ZPL editor; confirm cursor remains precisely at insertion point.
2.  **Line Numbers Scroll Test**: Add 30+ lines of ZPL; scroll vertically and horizontally; confirm line numbers follow identically.
3.  **Template Creation Test**: Create templates of kind "Barcode" (`2×1"`) and "Shipping" (`4×6"`); verify proper render and selection.
4.  **Clipboard Test**: Click "Copy ZPL" in non-secure context; confirm toast notification and clipboard content.
5.  **Search Filtering Test**: Search by location, SKU, and batch; verify case-insensitive filtering.
6.  **Responsive Layout Test**: Test at 1440px, 1024px, and 768px viewports; verify grid collapse and action deck accessibility.

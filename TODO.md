# TODO

Short-term work. The long-term plan is in [ROADMAP.md](ROADMAP.md).

## In progress

### v0.5: components on shared primitives
Desktop forms follow macOS 27 and touch forms iOS 27. Window behavior follows the platform the app runs on. Defaults sit inside the window, and other styles, such as a floating sidebar, are options on the same component.

Done:
- [x] Navigation bar with large title, scroll edge and title handover; toolbar with round buttons and a search field
- [x] iOS 27 look of regular glass: thin dark line on the side edges, lighter dark glass
- [x] Search field in the toolbar that opens in place with a close button
- [x] Bar title blurs only its letters (`Painter::text_blurred`), fonts in `Theme::typography`, Inbox page across the window with a Phone button

#### 1. Idiom: desktop and touch
- [x] `Theme::platform`, `Theme::idiom`, `Theme::button_order` and `Theme::long_press`, picked from the target and open to override, with a preview on the Settings page
- [x] Context menus on a secondary click, and on a long press of a touch screen or with the touch idiom
- [x] Alert buttons in the order of the platform
- [x] 44 point targets with the touch idiom
- [ ] Desktop sizes measured from macOS 27
- [ ] Desktop form of the navigation bar and toolbar

#### 2. Glass container
Several shapes that merge and split as one surface, with ids that morph between states.
- [x] `GlassContainer` with a spacing, `GlassContainer::union` and morph by id from frame to frame
- [x] `Glass::shapes` as an inline list for one or two shapes, so glass stops allocating every frame
- [x] Shapes blend only where their outlines face each other; glass splits off and springs back into its neighbour, and parting glass stretches a neck that snaps with a ripple
- [x] Content that moves with its glass and fades with glass that forms, fades, splits off or flows back
- [ ] Toolbar groups: several items on one piece of glass, built on `GlassContainer::union`
- [ ] Glass that merges and splits, as in the Photos search circle and the Safari bar
- [x] Search tab that splits off the tab bar: `TabBar::search_tab`

#### 3. Layout constraints and concentric corners
- [x] Flexible spacers, minimum and maximum sizes, items that share what is left of a row (`Fill`, `Ui::spacer`)
- [x] Concentric corners: `Ui::concentric` and `Ui::container_shape`
- [x] Concentric corners per corner: `Corner::Each`, a radius for each corner in the glass and shape shaders
- [ ] Use `Ui::concentric` in sheets, alerts and windows once their insets are measured
- [x] Widgets take at most the width offered, rows wrap, text truncates, settings rows stack, containers clip
- [x] Overflow menu in the navigation bar and toolbar, toolbar search that becomes a button
- [x] Toolbar spacers: `BarItem::Spacer`, as in the Select mode of iOS 27 Mail
- [x] Window minimum size taken from the minimum size of the content: `Ui::minimum`, `Context::min_window_size`, and `Options::min_size` as an option
- [ ] Sidebar that hides itself when the window gets narrow, with a button to show it
- [ ] Sidebar that runs edge to edge in the window, with a floating style as an option
- [ ] Split view and inspector column
- [ ] Sheet detents: medium and large, inset partial height sheets

#### 4. Presentations that grow out of their control
Menus already flow out of their control through `popup_from`; the rest moves onto it.
- [x] Sheets that grow out of their button: `Sheet::from` with `BarResponse::source`, measured on the New Message sheet of iOS 27 Mail
- [x] Confirmation dialog that grows out of its button: `confirmation`, measured on the delete confirmation of iOS 27 Photos
- [ ] Popover
- [x] Context menu with a preview of its target: `ContextMenu::preview`, measured on iOS 27 Photos at 120 fps
- [x] Menu sections, a palette row and chevron items: `MenuPalette`, `MenuItem::chevron`
- [ ] Nested submenus and inline pickers in menus (waiting on a recording of a submenu opening)

#### 5. Bars driven by scrolling
`ScrollArea` publishes its offset and speed, and bars read them.
- [ ] Large title stretch when the list is pulled down past the top (waiting on a recording of a list pulled down at the top)
- [x] Tab bar that minimizes on scroll, with the mini player as bottom accessory: `TabBar::accessory` and `TabBar::minimize_on_scroll`, measured on iOS 27 Music at 240 fps
- [ ] Desktop toolbar over scrolling content

#### Components on the primitives
- [ ] Date and time pickers: graphical and wheel for touch, a desktop form
- [ ] Wheel picker and page control
- [ ] Slider with tick marks and a neutral value
- [ ] Swipe actions and edit mode in lists
- [ ] Table with sortable and resizable columns, and an outline list with disclosure rows
- [ ] Token field
- [ ] Badges on tab bar items, sidebar rows and buttons
- [ ] Inactive windows: how glass and controls change when the window loses focus
- [ ] Check `CLEAR` and `THICK` against the footage: clear glass over photos, menus and sheets

#### References
The iOS 27 recordings are in `references/videos/v0.5/`. Render with `--phone DIR`, track the scroll of a recording with frame matching, and replay it with `--offsets FILE` to compare frame by frame.
- [ ] Batch 2 iPhone recordings: pickers, page control, swipe actions, palette menus, slider ticks, badges, iPad sidebar
- [ ] macOS 27 recordings at 60 fps and full size screenshots: toolbars, sidebar, split views, sheets, alerts, popovers, menus, pickers, tables, scrolling under the toolbar, inactive windows

## Next
- [ ] Web build of the showcase on a static page (GitHub Pages). wgpu runs on wasm32 through WebGPU (WebGL2 with the `webgl` feature) and winit draws into a canvas. To do in rust-glass: async adapter and device setup instead of `pollster`, `web-time` instead of `std::time::Instant`, no clipboard, trace file or AccessKit adapter on the web, a bundled font since the browser has no system fonts, then a wasm-bindgen build with an `index.html`
- [ ] Try the accessibility tree with VoiceOver on macOS (needs a Mac)
- [ ] Try the accessibility tree with Orca on Linux (needs a Linux desktop)
- [ ] Touch gestures with momentum
- [ ] The first frames of a full page blur cost about 24 ms on Intel UHD while the GPU clocks up from idle (album view). The sharp copy is gone and the inside is drawn at half resolution; what is left is the clock
- [ ] At 4K on Intel UHD a render pass over the scene costs about 7 ms even when it draws nothing (Vulkan and DirectX 12 alike), likely the driver resolving a compressed target at the low clock of the bench. Try fewer scene passes, or a scene texture without compression
- [ ] Check after a few pushes that the frame budget on the macOS runner stays steady now that times compare against the slowest run of the commit before

### Glass Studio: export settings as Rust
- [x] Glass Studio in place of the Material Lab: a slider for every `Material` field of the four theme materials, and the theme settings (glass tint, accent, dark mode, contrast, reduce transparency and motion)
- [x] Live preview on a button, a switch, a slider, a segmented control, a combo box, a tab bar and a lens, over any wallpaper
- [x] "Export as Rust" writes a `glass_theme.rs` with `pub fn material() -> Material` and `pub fn theme() -> Theme`, leaving out values that match the defaults
- [x] Copy the same code to the clipboard
- [x] Load an exported file back by parsing the values it wrote
- [x] A test that compiles an exported file
- [x] Four photo wallpapers from Unsplash in the showcase, in the style of the iOS 27 and macOS 27 abstract wallpapers

### Motion
- [ ] Check on the Windows desktop whether edges still look pixelated during morphs now that `Quality::Auto` ignores the clock up after idle; run with `RUST_GLASS_TRACE` to see the quality step of each frame
- [ ] Sheets and alerts could open on `Liquid` too, and the split button could use it for its drops
- [ ] The reference only shows menus from round buttons: check a menu from a long control (a pill like the color well) against iOS footage, especially whether it closes through a drop as it opens
- [ ] Per-corner give for a landing drop: iOS menus land lopsided for a frame or two, ours stay symmetric
- [ ] The album and `Context::morph` could squeeze and stretch with their change of speed like thumbs

### Keyboard
- [x] Arrow keys, Home, End and type to select in menus and combo boxes, with focus on the first item when a menu opens from the keyboard
- [x] Default button in alerts that Enter presses

### Look
- [x] Soft bright lip along the top of the held tab selection over white (2026-12-21)
- [x] Held tab selection at the size of iOS 27, 105 by 71 points, compared at the true scale of the clip (2026-12-21)
- [ ] Rainbow on the outline of a lifted slider thumb, brighter and more cyan on iOS 27
- [ ] Tinted light glass and large light panels over dark content (waiting on recordings)

### Speed
- [x] Bench repeats each page and interaction and keeps the fastest pass (2026-12-21)
- [ ] Several damage rectangles instead of one, for two things that animate far apart. Partial frames now match full redraws, so each area can be checked with `--exact`

## Backlog
- [ ] Drag and drop between windows and to other apps
- [ ] Image tests against stored reference renders
- [ ] egui integration (the approach is in the roadmap)

## Done (recent)
- [x] Robustness audit (2026-12-22): numbers and text of any kind, long labels, images of any size, a lost graphics device, covered windows, cancelled presses, links and password fields, deeply nested masks, long reordered lists
- [x] Glass tone and edge rebuilt from iOS 27 measurements (2026-12-21): brightness curve with full color, level rim, side line, transparency slider; `glass_shows_the_colors_that_ios_27_shows` pins the colors
- [x] Audit fixes (2026-12-21): keyboard focus inside alerts and sheets, scrolling and press glow independent of the refresh rate, idle tooltips, one glass for the overflow menu, text cache by font family, oversized glyphs
- [x] Overlay fixes (2026-12-21): a sheet dims only its own area, and the target of a context menu with a preview stays visible in every frame as it closes
- [x] Glass shader fixes (2026-12-21): the bend runs out smoothly in the neck between merging shapes, and wide rainbows take a step for every pixel and a half
- [x] Speed and cleanup pass (2026-12-03): a glass container keeps its lists from frame to frame, `Context::take` keeps the stored entry, springs at rest return at once, shared column layout code in `Ui`; the renderer grows its buffers for adaptive glass and glass levels on demand; `Corner::Each` for concentric corners per corner; README with a feature list and performance table, how the glass is drawn moved to the guide
- [x] Foundations (2026-11-30): `GlassContainer` with blending, unions and glass that flows in and out by id; `Fill`, `Ui::spacer` and `Ui::concentric`; inline glass shapes; KDE button order; `SettingsRow` controls that can grow; ids for equal items in `Ui::reorder`; warnings at the renderer's limits; a frame budget that tolerates a drifting runner; the Lists & Drag page down from about 960 to 310 allocations per frame
- [x] Platform and idiom (2026-11-30): `Platform`, `Idiom` and `ButtonOrder` in the theme, alert buttons in the platform's order, long press for context menus, 44 point touch targets, a platform preview on the Settings page; `card` and `glass_panel` share one layout, and one press slop serves taps, double clicks, long presses and drags
- [x] README header, badges and links, a section on what rust-glass does differently, a menu clip, and the preview rendered again (2026-11-28)
- [x] Menu drops (2026-11-28): popups grow out of a small round drop the control pinches into, flowing glass is a capsule instead of an oval, a growing drop stays round, a second right click closes the open context menu and opens a new one
- [x] Liquid motion (2026-11-28): `Liquid` fitted to the iOS 27 menu clip (about 4 px off per frame); every popup flows on it, fills on glass cards lift into their menu, context menus grow from a small drop; slider fill under the middle of the thumb until the ends, track shorter than the thumb's travel as on iOS
- [x] Motion pass (2026-11-28): thumbs and the tab bar blob shaped by change of speed, the same both ways and squeezed at either end; slider fill that reaches both ends; menus, combo boxes and the color well that grow out of their control's glass and flow back into it; context menus from the pointer; popup and window content kept inside the rounded glass; `Quality::Auto` that ignores the GPU clocking up after idle
- [x] v0.4 speed work (2026-11-28): the inside of large blurred glass drawn at half resolution (4 percent faster pages at 4K, album and sheet transitions 5 to 11 percent, same picture within one step of 8 bit color); `Quality` with an automatic step that drops glass shadows first (12 to 16 percent at 4K, a fifth of a menu or sheet opening); renderer lists and widget state reused from frame to frame (about 450 allocations per frame down to about 330, the rest inside wgpu), with the count in the frame budget
- [x] Fixes (2026-11-28): caret after a new line in multi-line fields, segmented selection centered at every scale, dark glass edges without a light band, a tighter tab bar blob checked against the iOS 27 clips
- [x] Speed pass (2026-11-27): frame budget per page and per interaction, checked in CI against the commit before; blurred glass skips the sharp copy (captures down about 70 percent); springs stop once their motion no longer shows (a switch rests after 61 frames instead of 153). Shader variants without the lens were measured and dropped: the branches are the same across a draw, so they cost nothing to skip
- [x] Tweaks pass against iOS 27 footage (2026-11-27): tab bar blob refraction, rainbow edge, size and settle; resting selection shade; soft glass edge; press glow; `Material::liquidity` in the Material Lab; drops that land where they were let go; album view that opened only when the pointer moved
- [x] Field report from building EqualizeR (2026-11-26): damage tracking with backdrops kept per pass, timed repaints and a waker, hidden drawing for warm pages, press to select in sidebars, unsmoothed and peak frame timings with a trace file, time-based cache retention, a growing glyph atlas, scroll area column and bar options, no panic in short scroll areas, window options for icon, start hidden, title bar and close
- [x] Docs pass for the v0.3 release: guide, README and roadmap (2026-11-26)
- [x] Polish pass (2026-11-26): gauge labels fit their ring with padding, flat progress bar, collapsing sections without a stall, menus and context menus that close in one motion, overlay blur that fades with the overlay, button labels without shake, a grab animation for drag sources, and album morphs that settle as soon as they are in place
- [x] Preview pictures and clips rendered again from the new showcase (2026-11-26)
- [x] Content blur during transitions: overlays, showcase pages and the album view (2026-11-26)
- [x] Elements morph from one view into another with `Context::morph` (2026-11-26)
- [x] Focus from the keyboard or a screen reader scrolls the widget into view (2026-11-26)
- [x] Reordered lists make room for the dragged item (2026-11-26)
- [x] Menus, alerts and sheets blur their content while they form (2026-11-26)
- [x] Nested masks combine, so a segmented control fades at the edge of a scroll area (2026-11-26)
- [x] Shorter README, roadmap and guide (2026-11-26), guide examples checked by the doc tests
- [x] Showcase that is easier to read: titled cards, labeled controls (2026-11-26)
- [x] API docs for every public item (2026-11-26)
- [x] Clear names and one module per widget (2026-11-26)
- [x] Compared the macOS and Linux renders from CI with Windows: glass matches, only the fonts differ (2026-11-26)
- [x] Accessibility tree through AccessKit, checked with Windows UI Automation (2026-11-26)
- [x] Horizontal and two axis scrolling, wheel routed per axis (2026-11-26)
- [x] Lists that lay out only the visible rows (2026-11-26)
- [x] Drag and drop, reorderable lists (2026-11-26)
- [x] Undo and redo in text fields, input method preview (2026-11-26)
- [x] Showcase on DirectX 12 renders like Vulkan; macOS and Linux run in CI (2026-11-26)
- [x] Public repository, license, guide, v0.1.0 on crates.io and GitHub (2026-11-25)
- [x] Releases from pushes to main (2026-11-25)
- [x] Renderer, material, springs, text, input and layout (2026-11-25)
- [x] Slider and segmented control matched frame by frame to the reference clips (2026-11-25)
- [x] Tab bar blob refitted to the clip (2026-11-25)
- [x] Pass planning by overlap, from up to 22 passes to 3 (2026-11-25)

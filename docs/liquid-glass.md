# Liquid Glass on desktop

Wraith 0.14.0 brings the Android release's Liquid Glass to the Linux and Windows builds. This page
describes how the desktop implementation works and where it deliberately differs from the phone.

## Real backdrop, not a synthetic gradient

The glass surfaces are painted by [`egui_glass`](https://github.com/heonny/egui-glass) on eframe's
**wgpu** renderer. It takes a copy of the app background, blurs it, bends it with a lens near the
edge (Snell-style refraction and a little chromatic dispersion), and adds a tint, specular rim and
shadow. The application's cards, chips, buttons, connect control, navigation and settings groups all
use the same dark material derived from Wraith's palette.

The background goes through a `LiveBackdrop`: the active background (gradient, Space, Matrix, rain or
snow) is laid out in a second, off-screen egui pass and rendered to a texture before the glass pass.
The live simulation is advanced once per frame, outside the backdrop closure, so the copy cannot
double-step it. The headless screenshot tests have no wgpu render state and therefore use Wraith's
old translucent tint and rim; the installer does the same.

Photo backgrounds are uploaded as a static backdrop instead of a live one. Video backgrounds keep
the old translucent surface, because the decoded video texture is not available to the off-screen
pass. Android has the same limitation.

## Press glass

Every pressable glass surface animates its press amount with a damped spring. While held, the tint
alpha drops (the face gets clearer), the specular rim and border brighten, the surface gains a
little light and it swells slightly. Releasing springs back to rest. Static cards stay static.

## GlassLens navigation

The bottom bar has icon and label for every tab, with the selected one resting on a dark pill. A
quick tap sends a clear lens to the new tab while it swells 12% in width and 35% in height, then
settles into the dark pill. Pressing the selected tab opens the clear lens in place immediately.
Pressing another tab and holding for 100 ms, or dragging more than 4 dp, grows clear glass under the
pointer; it follows a drag and selects the tab under the pointer on release. The implementation uses
the reference 16/0.6 press, 14/0.75 slide and 40/0.999 drag springs, the 6% travel threshold and the
80 ms tap grace from GlassLens by Bilal Abdullah Gürşen (MIT).

## Refresh rate

There is no artificial 16/33/50 ms animation cap. Animated backgrounds, Matrix, precipitation, the
connect wave and the spring loops request the next frame each vsync, so the frame rate is the
display's refreshed rate (up to 120 Hz on a 120 Hz display). eframe's wgpu surface uses vsync.
Idle status checks still repaint at their slower intervals.

## Matrix

Matrix draws full-width katakana, digits and capitals on black, using the configured accent colour
and a bright head for each trail. It stays invisible until a connection starts. A column's cycle
spans the screen plus its trail on both sides, so the whole trail leaves through the bottom before
the column wraps. Glyph layout comes from egui's font cache; a Japanese-capable system font is used
when available, with an ASCII fallback.

## Attribution

- `egui_glass` by heonny — MIT License (https://github.com/heonny/egui-glass).
- GlassLens interaction model by Bilal Abdullah Gürşen — MIT License
  (https://github.com/bilalgursen/liquid-glass).
- Wraith's icons, fonts and flag assets are described in `THIRD_PARTY_NOTICES.md`.

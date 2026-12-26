# Liquid Glass on desktop

Reworked in Wraith 0.15.3 to match Wraith for Android 0.15. The materials are in `src/ui/glass.rs`, the navigation is in `src/ui/widgets.rs`, and the renderer is in `vendor/egui_glass`, a changed copy of [egui_glass](https://github.com/heonny/egui-glass) (MIT). eframe runs on wgpu.

## What the glass sees

egui paints in one pass, so a shader cannot read the pixels behind a widget. `egui_glass::capture` takes the shapes that are already on given layers, and draws them into a texture just before the frame itself. There are three such pictures:

| Source | Content | Used by |
| --- | --- | --- |
| `Wallpaper` | the background | cards, server rows, buttons, search |
| `Page` | the background and the current page | navigation, dialogs, messages |
| `Bar` | the page and the navigation with its icons | the moving lens |

Everything egui draws can be refracted: text, photos, video frames and other glass. `Page` is limited to the area around the navigation unless a dialog or a message is open, and `Bar` is drawn only while the lens is visible.

## The lens

The glass is a clear slab with a convex squircle rim. A ray that comes straight down is bent by the rim according to Snell's law (n = 1.5168) and meets the picture further inward. Fresnel's equations take light away where the surface turns steep, so the shift fades out at the very outline and there is no seam. The derivation is [PHYSICS.md](https://github.com/sohumsuthar/liquid-glass/blob/main/PHYSICS.md) of sohumsuthar/liquid-glass.

In corners all normals point at one centre. The normal uses a radius of at least the rim's width, and the shift stays below half of that radius, so the picture never collapses there.

Each colour has its own refractive index. Over a moving background (Matrix, rain, snow, stars) the picture is read for seven colours of the spectrum, with the weights of Kyant0/AndroidLiquidGlass, and the spread is exaggerated so that it can be seen. With rain or snow over a photo, the photo is split as well. The navigation lens always has a prism.

## Navigation

The gestures follow GlassLens from [bilalgursen/liquid-glass](https://github.com/bilalgursen/liquid-glass): a click sends the lens to the new tab; holding a tab for 100 ms or dragging more than 4 points opens it under the pointer; release selects the tab below it. Springs (omega / zeta): press 16/0.6, slide 14/0.75, drag 40/0.999, stretch 24/0.5. A moving lens gets up to 45% longer and 26% flatter (`nav_stretch`), and is pulled at most 12 points past the first or last tab (`nav_rubber`).

## Checking it without a window

`WRAITH_SHOTS=dir cargo test --release -- --ignored --test-threads=1 render_glass` renders real frames on the GPU and writes PNGs. `WRAITH_SCENES` picks backgrounds, pages and gestures, for example `matrix:servers:fling`. On a machine without a GPU, Mesa's lavapipe works too.

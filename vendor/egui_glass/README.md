# egui_glass, changed for Wraith

Based on [egui_glass 0.1.5](https://github.com/heonny/egui-glass) by heonny, MIT License (see `LICENSE`).
Kept: the wgpu paint callback, the uniform slots, the mip pyramid and the `Glass` container.

Changes:

- **Backdrop.** `capture` copies the shapes that are already on given egui layers into a texture, on the GPU.
  It replaces the second layout pass (`LiveBackdrop`) and the uploaded image (`set_backdrop`), and sees
  everything egui draws: text, photos, video frames and other glass.
- **Sources.** Glass picks what it refracts: the wallpaper, the whole page, or the page with the navigation bar.
- **Shader.** Clear glass with a Snell/Fresnel rim and a seven-colour prism, the same as in Wraith for Android.
  The lens equations come from [sohumsuthar/liquid-glass](https://github.com/sohumsuthar/liquid-glass) (MIT), the
  colour weights from [Kyant0/AndroidLiquidGlass](https://github.com/Kyant0/AndroidLiquidGlass) (Apache-2.0).
- The slider, button and toolbar widgets are gone.

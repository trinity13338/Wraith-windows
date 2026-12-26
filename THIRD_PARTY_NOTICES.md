# Third-party notices

The Windows release bundles these programs next to `Wraith.exe`:

- **Xray-core** v26.9.30 — Mozilla Public License 2.0. Source: https://github.com/XTLS/Xray-core/tree/v26.9.30
- **Wintun** 0.14.1 — prebuilt binaries license by WireGuard LLC (`LICENSE-Wintun.txt` in the release archive). https://www.wintun.net
- **geoip.dat / geosite.dat** — from the v2fly / Loyalsoldier projects.

Rust dependencies (egui/eframe, serde, ureq, rustls, tray-icon, windows-sys and others) are listed with their licenses in `Cargo.lock` and on crates.io.

## flag-icons

Server flags come from flag-icons v7.6.0 by Panayiotis Lipiridis, MIT License ([assets/LICENSE-flag-icons.txt](assets/LICENSE-flag-icons.txt)). The SVGs are packed into `assets/flags.png`; Nordic-cross flags are cropped from the 4x3 set so the cross stays left of centre. Upstream: https://github.com/lipis/flag-icons.

## Liquid Glass

The glass uses a changed copy of **egui_glass** by heonny (MIT, `vendor/egui_glass`) and follows the **GlassLens** interaction model by Bilal Abdullah Gürşen (MIT). Its shader uses the Snell and Fresnel lens equations of [sohumsuthar/liquid-glass](https://github.com/sohumsuthar/liquid-glass) (MIT License, Copyright (c) 2026 Sohum Suthar) and the seven-colour dispersion weights of [Kyant0/AndroidLiquidGlass](https://github.com/Kyant0/AndroidLiquidGlass) (Apache License 2.0, Copyright 2025 Kyant), changed. Their licence texts are in `vendor/egui_glass/licenses`.

### egui_glass — MIT License

MIT License

Copyright (c) 2026 heonny

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.


### GlassLens — MIT License

MIT License

Copyright (c) 2026 Bilal Abdullah Gürşen

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

# Wraith for Windows

Native Windows VPN client in Rust (egui) for VLESS / VMess / Trojan / Shadowsocks / Hysteria2 / WireGuard on **Xray-core**. This is the Windows edition of [Wraith for Android](https://github.com/trinity13338/Wraith-android).

> Русский: Wraith для Windows — нативный клиент на Rust на ядре Xray. Он понимает подписки (с заголовками Happ), JSON Xray и авто-конфиги с балансировщиками. Язык интерфейса — русский или английский, по языку системы. Работает в режимах системного прокси и TUN. С версии 0.13 интерфейс и возможности перенесены из Wraith для Android: градиент, звёздное небо, фото или видео, акцентные цвета (в том числе акцент Windows), приветствие, внешний IP и задержка через туннель, статистика по дням, которая никуда не отправляется.

<p>
<img src="docs/screens/home-connected.png" width="240">
<img src="docs/screens/servers.png" width="240">
<img src="docs/screens/stats.png" width="240">
<img src="docs/screens/settings.png" width="240">
</p>

## Wraith 0.15.3 — чистое стекло и призма / clear glass and a prism

The glass of Wraith for Android 0.15 comes to Windows:

- **Clear glass on every surface.** Server rows, cards, buttons and the navigation are transparent. The picture behind them stays sharp and bends at the rim by Snell's law. Dialogs and messages keep a light frost, because they lie on other text.
- **A prism at the rim.** Matrix glyphs, rain, snow and stars split into colours when they cross the edge of a glass surface. A gradient, a photo or a video is bent without a rainbow.
- **The navigation refracts the page.** Lists show through the bar, and the moving lens bends the icons and labels below it. The lens stretches with speed up to a limit and gives way a little at the ends.
- **Glass over a video.** Video backgrounds are refracted too.
- **Faster connecting.** The button answers at once, and the core is started once instead of twice.

## Wraith 0.14.0 — большое обновление / big update

This is a major release:

- **Liquid Glass throughout.** Cards, chips, buttons, the connect control, the bottom navigation, settings groups and the Servers and Stats screens sample the live app background through the GPU (`egui_glass` on wgpu). Photo backgrounds are sampled as a static backdrop; video backgrounds keep the legacy translucent surface, because the decoded video texture cannot be copied into the off-screen glass pass (the same limitation as on Android).
- **Interactive press glass.** Pressable glass controls clear their tint and dark face while held, brighten the rim and glow, and swell with a spring; release springs back.
- **GlassLens bottom navigation.** Every tab has an icon and label, the selected tab rests on a dark pill, and quick taps send a clear glass lens across the bar (swelling 12% wider and 35% taller while travelling). Holding the selected tab opens the lens in place; holding another for 100 ms or dragging opens clear glass under the pointer, which follows a drag and selects the tab under it on release. The reference 16/0.6 press, 14/0.75 slide and 40/0.999 drag springs and the 6% travel threshold are used.
- **Native refresh-rate animations up to 120 Hz.** Liquid Glass, Matrix, Space, precipitation and spring loops run on egui's frame clock with no artificial FPS cap; eframe's wgpu vsync follows the display refresh rate.
- **Matrix.** Black falling glyph columns in the chosen accent colour; the screen stays empty until a connection starts the stream. Every trail leaves the bottom before its column wraps.

Details: [Liquid Glass](docs/liquid-glass.md).

Для видеофона нужен FFmpeg. Wraith ищет `ffmpeg.exe` рядом с приложением и в PATH. Выберите **Настройки → Фон, цвета и приветствие → Видео**. В том же меню можно включить «Космос» и «Matrix».

## Download

Get the latest [release](https://github.com/trinity13338/Wraith-windows/releases/latest):

- **`Wraith-Setup-*.exe`** — the installer.
  - Installs into `Program Files`, where only administrators can write.
  - Creates a Task Scheduler task with highest privileges. Wraith then starts elevated without a UAC prompt each time, which TUN needs; autostart at logon uses the same mechanism.
  - Uninstall from Settings → Apps.
- **`Wraith-Windows-*-x64.zip`** — the portable build. Unpack it and run `Wraith.exe`.

## Features

- **The Android app's interface (0.15).**
  - In **Settings → Background, colours and greeting**, choose a live gradient, Space, Matrix, a photo or a video. The stars in Space drift slowly on black and accelerate in a new direction on each connection. Matrix draws falling glyphs in the accent colour on black and stays empty until a connection starts the stream.
  - **Liquid Glass** on every surface, drawn on the GPU: clear, bent at the rim, with a prism over moving backgrounds. The bottom navigation follows the GlassLens interaction model from `bilalgursen/liquid-glass`. See [Liquid Glass](docs/liquid-glass.md).
  - For video backgrounds, install FFmpeg so `ffmpeg.exe` is on PATH or place it next to Wraith. Choose an MP4, M4V, MOV, WebM, MKV or AVI file. Wraith saves a local copy and loops it silently at 24 fps. Adjust the dimming in the same menu. Switching backgrounds keeps your saved photo and clip.
  - Accent colours: presets, the colour of your photo, or the Windows accent colour.
  - A greeting, live stats in a fixed grid (time, exit IP, delay through the tunnel, speed), a connect button with packets running through it at the speed of the traffic, and a floating tab bar: Home, Servers, Statistics, Settings.
- **Statistics that stay on the computer.** Live speed chart, this session, and daily totals for the last 14 days in `traffic.json`. Nothing is uploaded.
- **Servers.** Flags, latency chips, favourites, subscription usage and expiry notices; edit a server's link or JSON, view its configuration, run diagnostics (the core checks the config).
- **Backup.** Export servers, subscriptions, rules and settings to a JSON file and restore them.
- **Import.** Share links, HTTPS subscriptions with Happ headers (usage, expiry, announce, routing profile), and full Xray JSON, including multi-server configs with balancers (`leastPing` + `observatory`).
- **Russian or English** interface, picked from the Windows display language.
- **System proxy and TUN** as independent switches; both are on by default. In TUN mode, routing rules can match programs (`.exe`).
- **Latency checks through the proxy.** Each row shows its result as soon as it finishes.
  - Every server of an auto config is checked, and the best result counts.
  - Keep-alive mode measures the server round trip without the handshake.
  - TCP and ICMP checks are available too.
- **DNS** is the system's by default. The provider's DNS from JSON and your own DoH/DoT address are opt-in. IP addresses: Auto / IPv4 / IPv6. QUIC (UDP 443) can be blocked so browsers fall back to TCP.
- **Subscriptions** update in the background once their interval has passed (checked hourly), on start if you like, and can be pinged on start.
- **Desktop.** Tray icon, autostart, closing to the tray. Settings are encrypted with DPAPI.
- **Security.**
  - The Xray config is passed through stdin, so no runtime config file can be swapped while Wraith runs elevated.
  - Updates come from GitHub Releases. They are verified by SHA-256 and unpacked in memory.
  - Imported configs cannot open their own API listeners or services, and cannot write log or cache files.
  - The local proxy is reachable from the LAN only with a password.

## Building

You need Rust stable with the MSVC toolchain (Windows 10/11) and a DirectX 12- or Vulkan-capable graphics driver (Wraith renders with wgpu).

```sh
cargo build --release
```

Put the following next to `target/release/Wraith.exe`:

- `xray.exe`, `geoip.dat` and `geosite.dat` from the [Xray-core release](https://github.com/XTLS/Xray-core/releases);
- `wintun.dll` from [wintun.net](https://www.wintun.net).

The installer is the same program built with `--features setup`. The release zip is embedded through the `WRAITH_PAYLOAD` environment variable:

```sh
WRAITH_PAYLOAD=path/to/Wraith-Windows-x64.zip cargo build --release --features setup --target-dir target/setup
```

Tests: `cargo test`. `WRAITH_SHOTS=dir cargo test --release -- --ignored --test-threads=1 render_screens` draws every screen without a window into PNG files. They validate generated configs with the real cores when those cores are found in `../.tools`. `cargo test -- --ignored` adds end-to-end checks through a local Xray server.

## License

GPL-3.0-or-later (see [LICENSE](LICENSE)). Third-party components: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

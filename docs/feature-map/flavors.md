# Flavors

The images: base, desktop, display server, and what only some of them do.

Specs: image-build: Supported base images, Desktop flavors, Architectures, Bundled software, Published images, GNOME flavor, GNOME dock, Single workspace, Wayland flavor. desktop-runtime: Single entrypoint process, Supervised desktop process set, Desktop user, VNC options, Screen resolution, Extra supervised programs, Graceful shutdown, GNOME session, UTF-8 locale, Sound server, Text input on Wayland, logind stand-in, VNC server for GNOME on Wayland. web-gateway: WebRTC streaming, WebRTC signaling, Web client WebRTC view, Web client input method bridge.

## Sub-features

- bases: `ubuntu:26.04`, `ubuntu:24.04`, `debian:13`; amd64 and arm64.
- flavors: `xfce4` (X11), `gnome` (X11 on 24.04 and Debian 13, Wayland on 26.04), `labwc` (Wayland, 26.04 only).
- WebRTC: on Wayland flavors, H.264 and Opus over one UDP port `WEBRTC_PORT` (8443); falls back to VNC after 5 s; `?webrtc=0` forces VNC; `WEBRTC_HOST` behind a proxy. Sound starts muted.
- IME bridge: Chinese, Japanese and Korean typed with the viewer's own input method.
- VNC: port 5900 with `VNC_PASSWORD`; in `labwc` viewers need Apple Remote Desktop auth with the desktop user's name.
- extra programs: `[program:<name>]` in `/etc/supervisor/conf.d/*.conf`.
- shutdown: `docker stop` closes Chromium through CDP so cookies are written.
- resolution: follows the window, or `RESOLUTION`; `XVNC_ARGS` on X11 only.

## How to reach it

`make build BASE_IMAGE=ubuntu:26.04 FLAVOR=labwc TAG=check-labwc`, then run with `-p <port>:80 -p 8443:8443/udp`.

## Driving it

- Every flavor: healthy, `mcp.sh screenshot`, a click and `type '{"text":"中文 hello"}'` into a terminal, `list_windows`.
- WebRTC: open the page in a real browser, wait for the speaker button, check `?webrtc=0` shows the VNC picture.
- IME: in a browser with a CJK input method, type into a desktop text editor; the composed text arrives.
- Extra program: mount a `clock.conf`, kill the program, it comes back.
- Shutdown: sign in to a test page, `docker stop`, start again with the home on a volume: still signed in.

## Gotchas

- WebRTC needs the UDP port published and a browser that can play H.264; a headless browser usually falls back to VNC after 5 s and passes every check except WebRTC.
- `labwc` has no window positions in `/api/windows` and draws Chromium in software.
- GNOME on 26.04 takes longer to become healthy and idles near 950 MiB; give it `--shm-size 1g` or more.
- arm64 images built on an amd64 host run under emulation and are slow enough to time out waits; prefer a native host.
- GNOME Files does not run as root.

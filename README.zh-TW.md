# DeskDuet

[English](README.md) | 繁體中文

[![ci](https://github.com/fcwu/deskduet/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/fcwu/deskduet/actions/workflows/ci.yml)

*A desktop for humans and AI, in harmony.*

---

<a href="https://www.infistar.cc/register?aff=B7D7HUFR&ref_source=link" rel="sponsored nofollow"><img src="screenshots/infistar-zh-2x1.png" width="700" alt="DeskDuet × Infistar 無限星河AI"/></a>

<strong>DeskDuet × <a href="https://www.infistar.cc/register?aff=B7D7HUFR&ref_source=link" rel="sponsored nofollow">無限星河AI（Infistar）</a></strong>｜Claude、GPT、Gemini、Grok、DeepSeek 等全家桶，一個 Key，官方價的零頭

- 💥 低至官方 0.1 折，省 99%：同樣的模型，只花官方價的零頭
- ✅ 官方管道，100% 官方純血模型：不降智、不摻水，每個模型都能驗真
- ⚡ 上千線路安全冗餘自動切換：一條線出問題馬上換下一條，不再總是報錯
- 🧩 200+ 個模型、16 個品牌：文字、圖片、影片一個 Key 全搞定
- 🏆 100+ 頂級開源專案都在推薦，最高 10 萬+ star
- 🎯 用同一個 API Key 驅動桌面與瀏覽器自動化 AI agent，跑通多模型工作流
- 🎁 DeskDuet 使用者專屬：透過 <a href="https://www.infistar.cc/register?aff=B7D7HUFR&ref_source=link" rel="sponsored nofollow">無限星河AI（Infistar）</a> 專屬連結註冊直接送 ¥5

---

DeskDuet 把 Ubuntu 或 Debian 桌面裝進 Docker 容器，直接在瀏覽器裡打開。你隨時都能進去看：Wayland 桌面有影像也有聲音，想接手就直接拿滑鼠。

你的 AI agent 同時在同一個桌面上工作，透過 MCP 或 HTTP API 截圖、操作滑鼠鍵盤，也能用 DevTools protocol 操作瀏覽器。它點的每一下你都看得到。

<img src="screenshots/agent-working.jpg" width=700 alt="agent 在 Chromium 打字：游標帶 Agent 標籤，頂端列顯示 Agent working"/>

桌面有 Xfce、Ubuntu 外觀的 GNOME，或 Wayland 上的 labwc。

DeskDuet 到 6.x 為止叫 `docker-ubuntu-vnc-desktop`。那些 image 留在 `ghcr.io/fcwu/docker-ubuntu-vnc-desktop`，不再更新；請改用 `ghcr.io/fcwu/deskduet`。

容器的 entrypoint 是一支 Rust 程式 `vncd`。它啟動 VNC server 和桌面並維持運作，同時提供瀏覽器用戶端、VNC WebSocket 橋接和一組小型 HTTP API。細節見 [ARCHITECTURE.md](ARCHITECTURE.md)。

- [快速開始](#快速開始)
- [功能](#功能)
- [環境變數](#環境變數)
- [Wayland 桌面的影音](#wayland-桌面的影音)
- [放在 reverse proxy 後面](#放在-reverse-proxy-後面)
- [額外程式](#額外程式)
- [Agent API 與 MCP](#agent-api-與-mcp)
- [疑難排解](#疑難排解)
- [授權](#授權)

## 快速開始

啟動容器，開 `6080` port：

```shell
docker run -p 6080:80 -v /dev/shm:/dev/shm ghcr.io/fcwu/deskduet
```

瀏覽 http://127.0.0.1:6080/

<img src="screenshots/ubuntu-26.04-xfce4.jpg" width=700/>

工具列浮在頁面頂端中央，滑鼠離開兩秒後會收起，只留一個小把手；滑鼠碰到把手才會再出現，按圖釘可以讓它一直顯示。工具列上有兩個設定要注意：

- **聲音預設關閉。** `labwc` 和 Ubuntu 26.04 的 `gnome` 要按橘色的喇叭按鈕才聽得到桌面的聲音；每次打開頁面都會從靜音開始。按鈕在 WebRTC 畫面開始播放後才出現。其他 image 沒有聲音。
- **桌面大小跟著瀏覽器視窗。** 想固定大小，到設定（齒輪）關掉 **Resize desktop with window**；瀏覽器會記住這個選擇。

### Image tag

Image 發佈在 `ghcr.io/fcwu/deskduet`，支援 `linux/amd64` 和 `linux/arm64`。每個 release 發佈 `<version>-<base>-<flavor>` 格式的 tag；`<version>` 和 `latest` 指向最新 release 的 `<version>-ubuntu-26.04-xfce4`。

| Base | Tag |
|------|-----|
| Ubuntu 26.04 | `<version>-ubuntu-26.04-xfce4`、`<version>-ubuntu-26.04-gnome`、`<version>-ubuntu-26.04-labwc` |
| Ubuntu 24.04 | `<version>-ubuntu-24.04-xfce4`、`<version>-ubuntu-24.04-gnome` |
| Debian 13 | `<version>-debian-13-xfce4`、`<version>-debian-13-gnome` |

除了 `latest`，每個 tag 都以 release 版本開頭，例如 `7.0.0-ubuntu-26.04-xfce4`。要自己 build，見 [DEVELOPMENT.md](DEVELOPMENT.md#build-and-run)。

依需求挑 flavor：

| Flavor | 桌面 | 顯示 | 影音 | 閒置記憶體 |
|--------|------|------|------|-----------|
| `xfce4` | Xfce | X11 | 無 | 約 130 MiB |
| 24.04 與 Debian 13 的 `gnome` | GNOME Shell | X11 | 無 | 約 460 MiB |
| `labwc` | labwc 加 waybar，輕量 | Wayland | 有，走 WebRTC | 約 80 MiB |
| 26.04 的 `gnome` | Ubuntu Desktop（GNOME Shell 50） | Wayland | 有，走 WebRTC | 約 950 MiB |

記憶體在 arm64 上量測。Ubuntu 上的 `gnome` 跟剛裝好的 Ubuntu Desktop 長得一樣：Yaru 主題、Ubuntu 桌布和 dock。容器裡沒有 systemd 和 logind，所以沒有電源管理和螢幕鎖定。

<img src="screenshots/ubuntu-24.04-gnome.jpg" width=700/>

## 功能

- **影音**：`labwc` 和 Ubuntu 26.04 的 `gnome` 透過 WebRTC 傳畫面和聲音；見 [Wayland 桌面的影音](#wayland-桌面的影音)。
- **Agent API 與 MCP**：截圖、滑鼠、鍵盤、視窗列表和瀏覽器；見 [Agent API 與 MCP](#agent-api-與-mcp)。
- **桌面大小跟著瀏覽器視窗**，或用 `RESOLUTION=1920x1080` 固定。
- **拖檔案進桌面**，檔案存到使用者家目錄。
- **輸入中文、日文、韓文**，用你電腦上的輸入法。
- **剪貼簿**雙向同步；自動同步需要 HTTPS 或 `localhost`。
- **Chromium** 每個 image 都有。
- **HTTPS 與子路徑**：透過 reverse proxy；見 [放在 reverse proxy 後面](#放在-reverse-proxy-後面)。
- **額外程式**跟著桌面啟動、結束後自動重啟；見 [額外程式](#額外程式)。

## 環境變數

不設任何變數就能用。例如要把桌面放在區網上、加上密碼，並用自己的帳號而不是 root 操作：

```shell
docker run -d -p 6080:80 \
  -e WEB_PASSWORD=web-secret \
  -e USER=doro -e PASSWORD=sudo-secret \
  -v /dev/shm:/dev/shm ghcr.io/fcwu/deskduet
```

| 變數 | 預設 | 說明 |
|------|------|------|
| `USER` | `root` | 桌面使用者，第一次啟動時建立並給 `sudo` 權限；桌面以這個使用者執行 |
| `PASSWORD` | `ubuntu` | `USER` 的密碼，給 `sudo` 用；root 不使用 |
| `LANG` | `C.UTF-8` | 桌面的 locale；image 裡有的 UTF-8 locale 都可以設 |
| `WEB_PASSWORD` | | 網頁用戶端與 HTTP API 的密碼，見[密碼](#密碼) |
| `COOKIE_NAME` | `deskduet_session_<port>` | 登入 cookie 的名稱；見[密碼](#密碼) |
| `HTTP_PORT` | `80` | 容器內網頁用戶端的 port |
| `RELATIVE_URL_ROOT` | | 同時在 `/<prefix>/` 下提供服務；見 [子路徑](#子路徑) |
| `MODE` | `person` | 設 `agent` 給 AI agent 操作、你在旁邊看的桌面：可接手與交還、顯示頂端列、記錄 agent 的輸入；見[給人用或給 agent 用的桌面](#給人用或給-agent-用的桌面) |
| `AGENT_API` | `true` | 設 `false` 關閉給 AI agent 用的截圖、輸入、MCP 和瀏覽器 endpoint；見 [Agent API 與 MCP](#agent-api-與-mcp) |
| `OBSERVATION_CHECK` | `MODE=agent` 時為 `implicit`，否則 `off` | 拒絕瞄準舊畫面的輸入：`implicit`、`strict`（第一張截圖前的輸入也拒絕）或 `off`；見[瞄準舊畫面的輸入](#瞄準舊畫面的輸入) |
| `BROWSER_PROFILES` | agent 可以開 task 的瀏覽器 profile 名稱，以逗號分隔，例如 `work,shop`：小寫字母、數字與 `-`，最多 8 個。每個 profile 是一個獨立的 Chromium，登入狀態存在 `~/.config/deskduet/profiles/<name>`。預設沒有 |
| `APPROVAL_REQUIRED` | agent 每次呼叫都要等人核准的工具：`click`、`move`、`drag`、`scroll`、`key`、`type`、`exec`、`write_file`、`clipboard_set`、`browser_click_ref`、`browser_fill_ref`，以逗號分隔。預設不需要 |
| `VNCD_STATE_DIR` | `/var/lib/deskduet` | vncd 存放 action journal 的目錄；見[重試與中斷的動作](#重試與中斷的動作) |
| `TOP_BAR` | `MODE=agent` 時為 `control,recording,activity` | 每個頁面都用頂端列取代 dock，例如 `activity,logout`、`all` 或 `none`；見[頂端列](#頂端列) |
| `RECORD` | `off`；`MODE=agent` 時為 `agent` | 記錄輸入前後的畫面：`agent` 只記 agent 的輸入，`all` 連人的輸入也記，`off` 不記；見 [活動紀錄](#活動紀錄) |
| `RECORD_TEXT` | `false` | 設 `true` 在活動紀錄裡存打的文字；否則只存打了幾個字 |
| `ACTION_LOG_DIR` | | 另外把活動紀錄寫到這個目錄，檔名是 `<seq>.json` 和 `<seq>.jpg` |
| `RESOLUTION` | 跟著瀏覽器視窗 | 固定解析度，例如 `1920x1080` |
| `VNC_PASSWORD` | | 只給連 5900 port 的 VNC viewer 用，見[密碼](#密碼) |
| `XVNC_ARGS` | | 額外的 [Xvnc](https://tigervnc.org/doc/Xvnc.html) 參數，例如 `-ZlibLevel 1`；Wayland 上會忽略並印出警告 |
| `WEBRTC_PORT` | `8443` | 僅 Wayland：WebRTC 串流的 UDP port；用 `-p 8443:8443/udp` 開出來 |
| `WEBRTC_HOST` | 頁面網址的 host | 僅 Wayland：瀏覽器送 WebRTC 串流的目標位址；見 [Wayland 桌面的影音](#wayland-桌面的影音) |
| `VNCD_LOG` | `info` | `vncd` 的 log filter，例如 `debug` |

`PASSWORD`、`WEB_PASSWORD`、`VNC_PASSWORD` 會從桌面所有程序的環境變數中移除。

### 密碼

`WEB_PASSWORD` 保護網頁、VNC WebSocket 和所有 `/api/` 路徑。瀏覽器會看到登入頁；腳本和 agent 帶 `Authorization: Bearer <password>`。沒設的話，連得到這個 port 的人都能操作桌面。

登入在 7 天沒用或容器重啟後失效。登入 cookie 以網址裡的 port 命名，例如 `deskduet_session_6081`，網址沒有 port 時是 `deskduet_session`，所以同一台主機不同 port 的容器可以同時登入，登出其中一個不影響其他的。在 reverse proxy 後面，不同 host name 或不同[子路徑](#子路徑)的 instance 也各有各的 cookie。proxy 用同一個 host name 和路徑提供多個 instance 時（例如兩個 port 轉送時帶同樣的 upstream `Host`），請設 `COOKIE_NAME`。

`VNC_PASSWORD` 只給連 5900 port 的 VNC viewer 用。VNC 只取前 8 個字元，加密也弱，所以 5900 port 不要對外開，或只綁 `127.0.0.1`。

## Wayland 桌面的影音

`labwc` 和 Ubuntu 26.04 的 `gnome` 透過 WebRTC 把桌面以 H.264 影像加 Opus 聲音送到瀏覽器，host 不需要音效裝置或 kernel module。鍵盤滑鼠仍走 VNC。除了網頁 port 也要開 WebRTC 的 UDP port，打開頁面後按工具列的喇叭按鈕開聲音：

```shell
docker run -p 6080:80 -p 8443:8443/udp ghcr.io/fcwu/deskduet:<version>-ubuntu-26.04-labwc
```

`labwc` 是輕量的選擇：[labwc](https://labwc.github.io) compositor 加 waybar 面板、foot 終端機和 Chromium，閒置約 80 MiB。為了省記憶體，這裡的 Chromium 不支援 WebGL，改用軟體繪圖。26.04 的 `gnome` 是完整的 Ubuntu Desktop（GNOME Shell 50），因為 GNOME Shell 用軟體繪圖，閒置約 950 MiB。

<img src="screenshots/ubuntu-26.04-labwc.jpg" width=700/>

- 所有觀看者共用一個 UDP port `8443`；要換 port，設 `WEBRTC_PORT` 並開那個 port。瀏覽器 5 秒內連不到時，頁面改顯示 VNC 畫面。加上 `?webrtc=0` 只用 VNC。
- Reverse proxy 不轉送 UDP，放在 proxy 後面時把 `WEBRTC_HOST` 設成瀏覽器連得到的 Docker host 位址。沒有 TURN server。
- `labwc` 設了 `VNC_PASSWORD` 時，連 5900 port 的 VNC viewer 也會要使用者名稱：就是桌面使用者，沒設 `USER` 時是 `root`。viewer 必須支援 Apple Remote Desktop 認證。26.04 的 `gnome` 只認 `VNC_PASSWORD` 的前 8 個字元。
- `labwc` 的 `/api/windows` 不提供視窗位置和大小，因為 Wayland 不讓其他程式知道視窗在哪。
- GNOME 的檔案管理員（Files）不能以 root 執行：要用就設 `USER`。

## 放在 reverse proxy 後面

容器只提供 HTTP。要 HTTPS，就在前面放一個終結 TLS 的 reverse proxy，把所有請求轉到 HTTP port，包含 WebSocket upgrade（`/websockify` 和 `/api/clipboard`）。

瀏覽器的剪貼簿自動同步需要 HTTPS 或 `http://localhost`，遠端使用者應該透過 TLS proxy 連線。

**Caddy** 會自己申請和更新憑證，預設就轉送 WebSocket upgrade。桌面容器可用 `desktop:80` 連到時的 `Caddyfile`：

```
desktop.example.com {
	reverse_proxy desktop:80
}
```

本機測試時，site address 用 `localhost` 並加上 `tls internal`，就會拿到自簽憑證。

![透過 Caddy 以 HTTPS 連線的桌面](screenshots/reverse-proxy-caddy-https.jpg)

**nginx** 要明確轉送 upgrade header，並給閒置的 VNC 和 `/api/state` 連線長 timeout：

```nginx
map $http_upgrade $connection_upgrade {
    default upgrade;
    ''      close;
}

server {
    listen 443 ssl;
    server_name desktop.example.com;
    ssl_certificate     /etc/nginx/ssl/desktop.crt;
    ssl_certificate_key /etc/nginx/ssl/desktop.key;

    location / {
        proxy_pass http://127.0.0.1:6080;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection $connection_upgrade;
        proxy_set_header Host $host;
        proxy_read_timeout 1d;
        proxy_buffering off;
    }
}
```

**Cloudflare Tunnel**（`cloudflared`）不需要憑證也不用開 port：把 public hostname 指到容器的 HTTP 服務，例如 `http://desktop:80`。WebSocket 不用額外設定。用 Cloudflare Access 或 `WEB_PASSWORD` 保護這個 hostname，否則任何拿到網址的人都能用這個桌面。

### 子路徑

要在 `https://example.com/desk/` 這種子路徑下提供桌面，把 `RELATIVE_URL_ROOT` 設成不含前後斜線的路徑，proxy 原封不動轉送 `/desk/`，不要拿掉前綴：

```shell
docker run -p 6080:80 -e RELATIVE_URL_ROOT=desk ghcr.io/fcwu/deskduet
```

之後 `http://127.0.0.1:6080/desk/` 和根路徑都能開桌面。

## 額外程式

`/etc/supervisor/conf.d/*.conf` 裡的 `[program:<name>]` 區段會在桌面啟動後執行，結束後自動重啟。支援的 key：`command`、`user`、`directory`、`environment`、`priority`、`autostart`。這些程式會拿到 `DISPLAY=:1`；Wayland 上改拿 `WAYLAND_DISPLAY` 和 Xwayland 的 `DISPLAY=:0`，GNOME on Wayland 還有 `XAUTHORITY`。

```ini
[program:clock]
command=/usr/bin/xclock
user=doro
```

```shell
docker run -p 6080:80 -e USER=doro -v ${PWD}/clock.conf:/etc/supervisor/conf.d/clock.conf ghcr.io/fcwu/deskduet
```

只想在桌面啟動時跑一次的指令，放一個 `.desktop` 檔到桌面使用者的 `~/.config/autostart`。

## Agent API 與 MCP

AI agent 可以透過 HTTP 或 [MCP](https://modelcontextprotocol.io) 截圖、點擊、打字、列出視窗，不需要 VNC client，image 裡也不用 `xdotool`。

```shell
docker run -p 6080:80 -e WEB_PASSWORD=secret \
  -v /dev/shm:/dev/shm ghcr.io/fcwu/deskduet
```

加到 Claude Code 當 MCP server：

```shell
claude mcp add --transport http desktop http://localhost:6080/api/mcp \
  --header "Authorization: Bearer secret"
```

然後直接用一般的話問 Claude，例如：

- 「截一張桌面的圖，告訴我開了什麼。」
- 「開終端機，執行 `uname -a` 和 `df -h /`，告訴我結果。」
- 「開 Chromium 到 https://example.com，捲到最下面，告訴我連結文字。」
- 「把 Chromium 視窗拖到螢幕右下角。」
- 「在 Chromium 開 http://host.docker.internal:3000，用測試帳號註冊，告訴我有沒有哪頁壞掉。」（`host.docker.internal` 是 Docker host；Linux 上 `docker run` 要加 `--add-host host.docker.internal:host-gateway`。）

MCP 工具有 `screenshot`、`click`、`move`、`drag`、`scroll`、`key`、`type`、`list_windows`、`wait`。同樣的操作用 HTTP：

```shell
curl -H 'Authorization: Bearer secret' -o screen.png 'http://localhost:6080/api/screenshot?max_width=1280'
curl -H 'Authorization: Bearer secret' -H 'Content-Type: application/json' http://localhost:6080/api/input -d '{"actions": [
  {"type": "click", "x": 640, "y": 400},
  {"type": "type", "text": "中文 hello"},
  {"type": "key", "keys": "ctrl+s"}
]}'
curl -H 'Authorization: Bearer secret' http://localhost:6080/api/windows
curl -H 'Authorization: Bearer secret' -H 'Content-Type: application/json' http://localhost:6080/api/wait -d '{"until": "idle", "idle_ms": 1000}'
```

- 座標是螢幕像素。縮小的截圖會在 `X-Screen-Width`/`X-Screen-Height`（HTTP）或文字內容（MCP）附上實際大小。
- 動作：`move`、`click`（`button`、`count`）、`down`/`up`、`drag`（`from`、`to`）、`scroll`（`dx`、`dy`，單位是滾輪格數）、`key`（xdotool 名稱，例如 `Return`、`ctrl+shift+t`、`super`）、`type`（任何 UTF-8 文字）、`wait`（`ms`）。整個請求先檢查過才會執行。
- `wait` 省下反覆截圖。`{"until": "change"}` 在畫面跟上一張截圖不同時立刻回來；加 `"since": "now"` 或還沒截過圖時，改跟呼叫當下的畫面比。`{"until": "idle", "idle_ms": 1000}` 在畫面靜止這麼久之後回來，例如網頁載入完。畫面本來就沒動也算靜止，所以剛啟動程式或開網頁、新視窗還沒畫出來時，要加 `"change_first": true`：先等畫面跟上一張截圖不同，加 `"since": "now"` 時改跟呼叫當下的畫面比，再等它靜止。兩者最多等到 `timeout_ms`，預設 10000，上限 60000。`region`（`x`、`y`、`width`、`height`）只看畫面的一部分，例如進度條。回應有 `timed_out` 和 `changed`，只有 `"screenshot": true` 才附截圖，可用 `max_width`/`max_height` 縮小。游標閃爍或面板時鐘不算變化，整個畫面上只多打一個字也不算：要看這種變化，就用 `region` 框住輸入欄。變化由顯示伺服器通知，畫面不動時等待不耗資源。
- Agent API 操作桌面的權限跟 VNC viewer 一樣。只要其他機器連得到這個 port，或你會用同一個瀏覽器逛其他網站，就要設 `WEB_PASSWORD`。來自其他網站的請求會被拒絕。設 `AGENT_API=false` 可以關掉 agent API。

MCP 也有執行指令、讀寫檔案和剪貼簿的工具，agent 不必在終端機裡打字再從截圖讀結果：

- `exec`（`command`、`timeout_ms`，預設 30000，最多 600000）：以桌面使用者身分在他的家目錄用 `sh -c` 執行，帶著桌面的 `DISPLAY` 或 `WAYLAND_DISPLAY`、`XDG_RUNTIME_DIR` 和 session bus，所以 `xdotool`、`wlr-randr`、`notify-send` 都碰得到桌面。回傳 exit code、stdout 和 stderr，各自超過 64 KiB 的部分會截掉並註明。逾時會砍掉整個 process group。留在背景的程式不會等它的輸出：開視窗請用 `mousepad >/dev/null 2>&1 &`。
- `read_file`（`path`、`encoding`）和 `write_file`（`path`、`content`、`encoding`）：桌面使用者家目錄裡的檔案，最大 8 MiB。相對路徑從家目錄算起。`encoding` 是 `text`（UTF-8，預設）或給二進位檔用的 `base64`。家目錄以外的路徑會被拒絕，透過 symlink 也一樣。寫出的檔案屬於桌面使用者，缺少的目錄會自動建立。
- `clipboard_get` 和 `clipboard_set`（`text`）：以文字讀寫桌面剪貼簿，每個桌面版本都支援。這裡設定的文字也會送到正在看桌面的瀏覽器。

`exec` 能做的事跟桌面自己的終端機一樣。`AGENT_API=false` 會連同其他 agent API 一起關掉這些工具。

`MODE=agent` 下使用者接手期間，`exec`、`write_file`、`clipboard_set` 會跟輸入工具一樣收到「Taken over by the user」錯誤；`read_file` 和 `clipboard_get` 照常可用。這三個工具執行時，頂端列和 dock 會把它們當成 agent 最後一個動作，顯示「Ran a command」、「Wrote notes.txt」或「Set the clipboard」，不會顯示指令、檔案內容或文字。

### 搭配 Infistar API 執行外部 Agent

DeskDuet 本身透過 MCP、HTTP 與 CDP 提供桌面與瀏覽器操作介面，未內建大型語言模型用戶端。使用 Claude Code、Codex 或其他 OpenAI 相容外部 agent 連接 DeskDuet MCP 時，可將模型端點指向 <a href="https://www.infistar.cc/register?aff=B7D7HUFR&ref_source=link" rel="sponsored nofollow">無限星河AI（Infistar）</a>，以單一 API Key 呼叫 Claude、GPT、Gemini、Grok、DeepSeek 等 200+ 模型（新帳號透過專屬連結註冊即送 ¥5 體驗額度）。

**Claude Code**（設定 `ANTHROPIC_BASE_URL` 時不要加上 `/v1`，並依上方步驟加入 DeskDuet MCP server）：

```shell
export ANTHROPIC_BASE_URL="https://infistar.ai"   # 中國大陸網路建議改用 https://infistar.cc
export ANTHROPIC_AUTH_TOKEN="YOUR_INFISTAR_API_KEY"
claude
```

**Codex / OpenAI 相容用戶端**（於 `~/.codex/config.toml` 設定含 `/v1` 的 `base_url`）：

```toml
model = "YOUR_EXACT_MODEL_ID"
model_provider = "infistar"

[model_providers.infistar]
name = "Infistar"
base_url = "https://infistar.ai/v1" # 中國大陸網路建議改用 https://infistar.cc/v1
env_key = "INFISTAR_API_KEY"
wire_api = "responses"
```

```shell
export INFISTAR_API_KEY="YOUR_INFISTAR_API_KEY"
codex
```

完整設定與模型 ID 查詢請見 [Claude Code 接入說明](https://doc.infistar.cc/client-integrations/claude-code)、[Codex 接入說明](https://doc.infistar.cc/client-integrations/codex) 與 [API 總覽](https://doc.infistar.cc/api-overview)（`YOUR_EXACT_MODEL_ID` 請以 `GET /v1/models` 回傳的精確模型 ID 替換）。

### 瞄準舊畫面的輸入

agent 點的是它幾秒前在截圖裡看到的位置。這段時間如果那裡跳出 dialog，或換了別的視窗在前面，點擊就會落在錯的東西上。`OBSERVATION_CHECK=implicit`（`MODE=agent` 的預設）時，vncd 會拒絕這種輸入：

- agent 拿到的每張截圖都會記成一個 observation，id 像 `obs_12`：MCP `screenshot` 的結果、`/api/screenshot` 的 `X-Observation-Id` header，以及 `wait` 帶 `screenshot: true` 時圖片旁邊都有。
- 輸入會跟最新一張截圖比對，或跟 `observation_id` 指定的那張比對。vncd 比對輸入瞄準的每個點附近的畫面，以及作用中視窗和它的位置、大小。接手或交還後，之前的截圖全部失效。
- 被拒絕的輸入什麼都不做。MCP 工具回傳以「Stale observation」開頭的錯誤，`structuredContent.error` 是 `stale_observation`；`/api/input` 回 `409`。agent 重新截圖再試一次。

按鍵和打字只檢查作用中視窗。agent 打開選單後沒截圖就點選項，第二次點擊會被拒絕。`strict` 連第一張截圖前的輸入也拒絕；`off` 不檢查。截圖是所有 client 共用的：同一個桌面上有兩個 agent 時，應該帶 `observation_id`。

### 重試與中斷的動作

每個會改變桌面的動作，包括 MCP 的 `click`、`move`、`drag`、`scroll`、`key`、`type`、`exec`、`write_file`、`clipboard_set` 和 `POST /api/input`，執行前都會先寫進 journal。每個動作有一個 id，例如 `act_7`，放在 MCP 結果的 `_meta.action_id` 或 HTTP 回應的 `actionId`。

- 做兩次會出事的動作，例如送出表單，就帶上 `idempotency_key`。回應遺失時，agent 用同一把 key 送出同樣的呼叫，會拿回第一次的結果，不會再執行一次。同一把 key 配上不同參數會被拒絕。失敗的動作可以用原本的 key 再試。
- 被中斷的動作是 `uncertain`，可能發生了也可能沒有。vncd 重啟、`exec` 逾時、或在 `exec` 執行中被接手都會造成中斷。這種動作的 key 會被拒絕。agent 用 MCP 工具 `actions`（`state: "uncertain"`）列出它們，截圖確認後，用 `resolve_action`（`action_id`、`happened`）逐一結案。
- `GET /api/journal?state=uncertain&limit=20` 可以透過 HTTP 讀 journal。

journal 在 `VNCD_STATE_DIR` 下的 `journal.jsonl` 保留最新 500 筆。內容是工具、id、狀態和摘要；打字內容與檔案內容只會出現在帶 key 的動作結果裡，每筆最多 16 KiB。

### 核准有風險的步驟

把每次呼叫都要等你同意的工具寫進 `APPROVAL_REQUIRED`，例如 `APPROVAL_REQUIRED=exec,write_file`。其他步驟 agent 也可以先用 MCP 工具 `request_approval` 問你，例如會付款或送出的點擊。

- 呼叫不會執行。網頁上出現一張卡片：agent 要做什麼、它瞄準的點在桌面上圈起來，以及它的 note，標明是 agent 自己的說法。
- 按「Approve once」後，只有那一次呼叫能在 10 分鐘內執行一次。參數不同會被拒絕；瞄準處的畫面變了，輸入也會被拒絕，agent 要重新看畫面再問一次。
- agent 用 `wait_approval` 等待，再帶 `approval_id` 重送同一個呼叫。走 HTTP 時，`POST /api/input` 回 `202` 和 `approvalId`；用 `GET /api/approvals/<id>?wait_ms=60000` 等待，再帶 `approval_id` 重送同樣的 actions。

agent 用 agent token 時，核准才擋得住 agent 自己核准自己。用網頁密碼或沒設密碼時，agent 可以像網頁一樣回答自己的卡片。

### Agent token

網頁密碼什麼都能開：網頁、每個 MCP 工具、`exec`、檔案，以及帶著 cookie 的 Chromium。改發 token 給 agent。打開 dock 的設定，選 Agent tokens，每個 agent 做一把，只給它需要的 scope：

| Scope | 開放 | MCP 工具 | 能取得你的權限 |
|---|---|---|---|
| `desktop:observe` | 截圖、視窗清單、等待畫面變化、action journal | `screenshot`、`list_windows`、`wait`、`actions` |  |
| `desktop:act` | 桌面上的滑鼠與鍵盤，包括在 terminal 打字 | `click`、`move`、`drag`、`scroll`、`key`、`type`、`resolve_action` | 是 |
| `browser:observe` | 以 accessibility snapshot 讀網頁 | `browser_snapshot`、`browser_wait` |  |
| `browser:act` | 透過 snapshot ref 操作網頁 | `browser_click_ref`、`browser_fill_ref`、`browser_run`、`browser_task_start`、`browser_task_stop` |  |
| `browser:profiles` | 在 `BROWSER_PROFILES` 列出的 profile 裡開 browser task，包含其登入狀態；也需要 `browser:act` | — |  |
| `browser:cdp` | `/api/browser` 的 Browser API：整個 Chromium，包括 cookie 與儲存的密碼 | — | 是 |
| `exec` | 以桌面使用者身分執行指令 | `exec` | 是 |
| `file:read` | 讀 home 裡的檔案 | `read_file` |  |
| `file:write` | 寫 home 裡的檔案，包括 `.bashrc` 這類啟動腳本 | `write_file` | 是 |
| `clipboard:read` | 讀剪貼簿 | `clipboard_get` |  |
| `clipboard:write` | 設定剪貼簿 | `clipboard_set` |  |

「能取得你的權限」：桌面以 root 執行，或 `PASSWORD` 是預設值時，這些 scope 能讀到網頁密碼，等於把你的權限交給 agent。見下方說明。

```shell
claude mcp add --transport http desktop http://localhost:6080/api/mcp \
  --header "Authorization: Bearer ddt_1a2b3c4d_..."
```

- token 只能用 agent API。它打不開網頁、不能接手或交還，也不能管理 token。
- MCP 只列出 token 允許的工具；其他呼叫會收到指出缺少哪個 scope 的錯誤，HTTP 回 `403`。
- token 可以設定到期。在同一頁撤銷後，該 agent 立刻失去存取，已開的 CDP 連線也會斷。
- journal 會記錄是哪把 token 做的動作。
- 也可以用 HTTP：帶網頁密碼呼叫 `GET /api/tokens`、`POST /api/tokens`（`{"label": "...", "scopes": [...], "expires_in_hours": 24}`）、`DELETE /api/tokens/<id>`。

token 需要 `WEB_PASSWORD`；沒有密碼時 agent API 本來就對所有人開放。token 以雜湊形式存在 `VNCD_STATE_DIR` 下的 `tokens.json`，本身只在建立時顯示一次。

token 要能限制 agent，前提是桌面使用者讀不到網頁密碼。有 `desktop:act` 的 token 能在 terminal 打字，能做的事就跟 `exec` 一樣。所以桌面要用另一個使用者跑，並設定它自己的 sudo 密碼：

```bash
docker run -p 6080:80 -e WEB_PASSWORD=secret -e USER=doro -e PASSWORD=sudo-secret -e AGENT_API=true ghcr.io/fcwu/deskduet
```

- `USER` 維持 `root` 時，root terminal 讀得到網頁密碼。只有不能打字、不能跑指令、不能寫檔、也不能用 raw CDP 的 token 還受限制。
- `PASSWORD` 維持 `ubuntu` 時，agent 猜得到 sudo 密碼，就能變成 root。
- 這兩種情況下，建立 token 時 vncd 會記一筆警告，Agent tokens 頁面也會顯示。

### 給人用或給 agent 用的桌面

DeskDuet 有兩種用法，`MODE` 為各自挑好預設值。你自己給的設定一律優先；`MODE` 不會開關 agent API，那仍由 `AGENT_API` 決定。

| | `MODE=person`，預設 | `MODE=agent` |
|---|---|---|
| 誰控制桌面 | 你；agent 也可以操作 | agent，直到你接手 |
| 頂端列 | 沒有，用 dock | `control,recording,activity`，除非 `TOP_BAR` 或 `?bar=` 另外指定 |
| 錄製 | 關閉，除非設了 `RECORD` | agent 的輸入，除非設了 `RECORD` |

```shell
docker run -d -p 6080:80 -e MODE=agent -e WEB_PASSWORD=web-secret \
  -v /dev/shm:/dev/shm ghcr.io/fcwu/deskduet
```

### 看著 agent 操作、隨時接手

agent 操作時，頁面會畫出帶「Agent」標籤的游標，點擊處有漣漪效果，dock 或頂端列顯示「Agent working」和最後一個動作。打字只顯示字數，不會顯示內容。只有 agent 在控制時才會畫出它的游標。

`MODE=agent` 下，桌面不是由 agent 控制，就是由你控制，一開始是 agent。你在網頁的桌面上點擊、拖曳、捲動或打字，就立刻接手：之後 `/api/input`、`/api/type` 和會改變桌面的 MCP 工具都回 `423 Locked` 和「Taken over by the user」，MCP client 會收到模型讀得懂的工具錯誤。任何按鍵都會接手，單按 Shift 或 Ctrl 也算。只移動滑鼠不算接手。截圖、`wait`、視窗清單和讀取照常運作，agent 可以看到你做了什麼。頂端列或 dock 上的「Take over」不用碰桌面也能接手。只有頂端列或 dock 的「Hand back」能讓 agent 繼續。`MODE=person` 下沒有接手這回事：agent 的輸入永遠不會被拒絕，`/api/control` 回 404。

<img src="screenshots/agent-taken-over.jpg" width=700 alt="在桌面上點一下之後，頂端列顯示 You are in control 和 Hand back"/>

`GET /api/control` 回 `{"by": "agent"}` 或 `{"by": "person"}`，`/api/state` 以 `control` 回報。頁面用 `PUT /api/control` 送 `{"by": "person"}` 接手、送 `{"by": "agent"}` 交還，跟其他 API 一樣受網頁密碼保護。沒有對應的 MCP 工具，agent 沒辦法自己把控制權拿回去。

#### 接手會停住什麼

agent 改變桌面的途徑不只一條，接手會全部停住：

| 途徑 | 你控制桌面期間 |
|---|---|
| `/api/input`、`/api/type`、MCP `click`、`move`、`drag`、`scroll`、`key`、`type` | 回 `423` |
| MCP `exec` | 拒絕；接手當下還在執行的指令連同 process group 一起結束 |
| MCP `write_file`、`clipboard_set` | 拒絕 |
| Browser API（`/api/browser`、`/json`、`/devtools`） | 回 `423`；已開的 CDP 連線會被關掉，Playwright 等 CDP client 要等你交還後重連 |
| 截圖、`wait`、視窗清單、`read_file`、`clipboard_get` | 照常可用 |

指令用 `setsid` 或 `nohup` 啟動的程式會離開該指令的 process group，不會被結束；需要撐過接手的長時間工作可以這樣啟動。

### 頂端列

給嵌入 DeskDuet 的頁面，或想一眼看出誰在控制的人，網頁用戶端可以在上方顯示一條頂端列取代 dock。網址帶 `?bar=`、設了 `TOP_BAR`，或 `MODE=agent` 時才會出現，否則還是 dock。`MODE=agent` 預設顯示 `control,recording,activity`。頂端列只顯示你列出的項目。滑鼠移到頂端列的每個項目上都會顯示說明。

<img src="screenshots/top-bar-all.jpg" width=700 alt="列出所有項目的頂端列，Settings 面板展開"/>

| 項目 | 顯示 |
|------|------|
| `control` | 誰在控制，以及 Take over 或 Hand back；只在 `MODE=agent` 出現 |
| `recording` | 桌面在錄製輸入前後畫面時亮起的紅點 |
| `activity` | agent 最後一個動作，以及打開[活動紀錄](#活動紀錄)的按鈕 |
| `keys` | 送給桌面的特殊鍵：Ctrl、Alt、Win、Tab、Esc 和 Ctrl+Alt+Del |
| `clipboard` | 跟桌面同步剪貼簿：桌面複製的文字會出現在這裡，這裡打的文字會送到桌面 |
| `resize` | 把桌面調整成視窗大小，桌面可以調整大小時才顯示 |
| `fullscreen` | 全螢幕 |
| `settings` | 畫面縮放、畫質和只能看不能操作 |
| `logout` | 登出，設了 `WEB_PASSWORD` 才顯示 |

項目寫在 `bar=` 後面，用逗號分隔：`http://localhost:6080/?bar=activity,logout`，或用 `-e TOP_BAR=activity,logout` 套用到每個頁面；網址優先。`?bar=all` 顯示所有適用的項目。`?bar=none` 頂端列和 dock 都不顯示，給用 API 自己做控制介面的頁面使用。

`MODE=agent` 下，頂端列沒有 `control` 時，在桌面上點擊照樣會接手，但沒有 Hand back 按鈕。拿掉 `control` 的人要自己交還：送下面的 `deskduet:handback` 訊息，或用 `PUT /api/control` 送 `{"by": "agent"}`。

放在 `<iframe>` 裡時頂端列會變精簡，外層頁面可以用 `postMessage` 追蹤狀態，`MODE=agent` 下還能接手與交還：

<img src="screenshots/iframe-host.jpg" width=700 alt="外層頁面以 ?bar=activity 嵌入 DeskDuet，自己放接手與交還按鈕"/>

```html
<iframe id="desk" src="https://desk.example.com/?bar=activity"
        allow="clipboard-read; clipboard-write; fullscreen"
        style="width: 100%; height: 720px; border: 0"></iframe>
<script>
  const desk = document.getElementById('desk');
  const origin = 'https://desk.example.com';
  window.addEventListener('message', (e) => {
    if (e.origin === origin && e.data.type === 'deskduet:state') {
      console.log('in control:', e.data.by, 'recording:', e.data.recording);
    }
  });
  desk.addEventListener('load', () => {
    desk.contentWindow.postMessage({ type: 'deskduet:get' }, origin);
  });
  function takeOver() {
    desk.contentWindow.postMessage({ type: 'deskduet:takeover' }, origin);
  }
  function handBack() {
    desk.contentWindow.postMessage({ type: 'deskduet:handback' }, origin);
  }
</script>
```

| 送給 DeskDuet 的訊息 | 作用 |
|----------------------|------|
| `{"type": "deskduet:takeover"}` | 接手，跟在桌面上點一下一樣；只限 `MODE=agent` |
| `{"type": "deskduet:handback"}` | 交還給 agent；只限 `MODE=agent` |
| `{"type": "deskduet:get"}` | 詢問目前狀態 |

回覆和之後每次變化都以 `{"type": "deskduet:state", "mode", "by", "recording", "agentAction"}` 送出，`MODE=person` 下 `by` 是 null，而且只送給外層頁面最後一則訊息的 origin。設了 `WEB_PASSWORD` 時登入 cookie 是 `SameSite=Strict`，外層頁面必須跟 DeskDuet 同一個 site，例如放在同一個 reverse proxy 後面。

### 活動紀錄

DeskDuet 可以記下每次輸入前後畫面的樣子，事後可以看到 agent 做了什麼、為什麼做。`MODE=agent` 或 `RECORD=agent` 時記錄 agent 的輸入，預設什麼都不記。用 dock 上的 Activity 按鈕或頂端列的 `activity` 項目打開。面板列出最新的 20 筆，新的在上面；點圖片可以看原尺寸，再點一下或按 Escape 關閉。

<img src="screenshots/activity-log.jpg" width=700 alt="活動紀錄面板列出 agent 每次輸入前後的畫面和它寫的 note"/>

- 輸入會開始一段錄製。輸入前一刻的畫面一定保留，接著每 500 ms 取樣一次，跟上一張保留的畫面差夠多才保留，最後一次輸入後 5 秒的畫面也一定保留。游標閃爍或時鐘跳動不算變化。
- 每張畫面列出它和上一張之間的輸入、是誰做的、agent 還是人，以及 agent 給的理由。Agent 在 `/api/input` 或任何 MCP 工具加上 `note` 就是理由：

```shell
curl -H 'Authorization: Bearer secret' -H 'Content-Type: application/json' http://localhost:6080/api/input -d '{
  "note": "open the login form",
  "actions": [{"type": "click", "x": 640, "y": 400}]}'
curl -H 'Authorization: Bearer secret' 'http://localhost:6080/api/actions?since=0'
curl -H 'Authorization: Bearer secret' -o frame.jpg http://localhost:6080/api/actions/12.jpg
```

- `RECORD=agent` 只記 agent 開始的錄製，是 `MODE=agent` 的預設；`RECORD=all` 連人的點擊和按鍵也記；`RECORD=off` 什麼都不記，是 `MODE=person` 的預設。
- `RECORD` 只決定啟動時的模式。桌面執行中可以用 Activity 面板的 Off、Agent、All 按鈕或 HTTP 切換，All 就是 `all`；關掉時，進行中的錄製會立刻結束：

```shell
curl -H 'Authorization: Bearer secret' http://localhost:6080/api/record
curl -X PUT -H 'Authorization: Bearer secret' -H 'Content-Type: application/json' \
  http://localhost:6080/api/record -d '{"mode": "off"}'
```

- 模式刻意不提供 MCP 工具：agent 不該能關掉記錄它自己動作的紀錄。
- MCP 的 `exec`、`write_file` 和 `clipboard_set` 也算 agent 的輸入。檔案只記路徑和大小，不記內容。
- 打的文字、`exec` 的指令和剪貼簿的文字預設只記長度，要設 `RECORD_TEXT=true` 才存內容，因為 `vncd` 分不出哪個是密碼。畫面會照實拍下螢幕上的東西，跟其他路徑一樣受 web 密碼保護。
- 記憶體裡保留最近 500 筆、最多 64 MiB 的畫面。設 `ACTION_LOG_DIR` 可以同時存到磁碟。
- `RECORD_AFTER_MS`、`RECORD_INTERVAL_MS` 和 `RECORD_THRESHOLD` 調整錄製方式，最後一個是變動像素的百分比；預設分別是 `5000`、`500` 和 `0.1`。

### 讀網頁：browser snapshot

透過 MCP，agent 可以用 `browser_snapshot` 把 Chromium 分頁讀成文字，再用 `browser_click_ref`、`browser_fill_ref` 對讀到的元素操作，不需要外部瀏覽器工具：

```text
snap_3 of tab 141E3D57… "Sign in" https://example.com/login
- heading "Sign in" [e4]
- textbox "Email" [e6]
- textbox "Password" (password) [e7]
- button "Continue" [e8]
```

- iframe、跨站 iframe、shadow root 與 portal 裡的元素都在樹裡。password 欄位永遠不顯示值。
- ref 只能用分頁最新那份 snapshot 的，而且元素的 role 與名稱要沒變。控制權換手後，所有 ref 都失效。
- 點擊會先把元素捲進畫面，被其他東西蓋住時拒絕，並送出真實的滑鼠事件。填寫會以打字的方式取代欄位內容。
- 點擊與填寫會寫進 action journal、接手時停住、可以透過 `APPROVAL_REQUIRED` 要求核准，也會出現在活動紀錄。
- 哪些點擊要先問你，由 agent 判斷：工具說明要求它在送出、付款、刪除或對外發布之前呼叫 `request_approval`。要每次點擊都等你核准，就把 `browser_click_ref` 加進 `APPROVAL_REQUIRED`。

在一個有巢狀與跨站 iframe、shadow root、portal 和虛擬列表的頁面上，snapshot 的大小約是 Playwright MCP 的一半，耗時 9 ms，對方約 245 ms。

### Browser run 與交給你處理的步驟

例行流程可以用 `browser_run` 一次送出多個步驟，以 role 與名稱找元素，不需要 ref：

```json
{"run_id": "profile-1", "steps": [
  {"goto": "https://example.com/profile"},
  {"fill": {"role": "textbox", "name": "Display name", "text": "Ann"}},
  {"click": {"role": "button", "name": "Save"}},
  {"assert": {"text": "Saved"}}
]}
```

- `click`、`fill`、`assert` 會等元素出現最多 5 秒，用 `timeout_ms` 可以等更久。按下後要更久才會出現的結果，例如報表產生完成，agent 會加一步 `{"wait_for": {"text": "Report ready", "timeout_ms": 60000}}`。
- 等完仍找不到元素或有多個符合、頁面跳到 run 沒列出的網站、assert 不成立時，run 停在 checkpoint，並附上當下頁面的 snapshot。
- agent 標了 `"ask": true` 的步驟會先等你核准。工具說明要求 agent 把送出、付款、刪除或對外發布的步驟都標上；`APPROVAL_REQUIRED` 則不論 agent 有沒有標，都讓點擊或填寫等你核准。
- 登入頁、captcha 或 `handoff` 步驟會交給你：卡片寫著 agent 需要你做什麼。接手、做完、交還，或按 Done；按「I will not」則告訴 agent 停下。agent 用 `browser_wait` 等待。
- 用同一個 `run_id` 重送同樣的步驟時，已經做過的動作會跳過，所以續跑不會重複儲存或送出。

### Browser task

agent 可以用 `browser_task_start` 開自己的分頁，並把 task id 傳給 browser 工具，這樣兩個 task 之間、task 與你之間就不會動到彼此的分頁。沒帶 task 的呼叫不會碰任何 task 的分頁。

- `isolated_context` 是預設值，開始時沒有 cookie 也沒有登入狀態，task 停止時整個丟掉。
- `shared_profile` 使用瀏覽器本身的 profile：你在那裡登入過的網站，task 都能用。

兩者都不是沙箱。它們和你自己的瀏覽跑在同一個 Chromium 裡，頁面能做的事情跟一般網頁一樣。

要讓 agent 以登入狀態使用某些網站，請設定 `BROWSER_PROFILES`，例如 `BROWSER_PROFILES=work`。以 `"profile": "work"` 開的 task 會在該 profile 自己的 Chromium 視窗中開啟，登入狀態在 task 之間與重新啟動後都會保留；把 `~/.config/deskduet/profiles` 掛成 volume，換容器也能保留。第一次由你自己登入：run 遇到登入頁時會把那一步交給你，之後的 task 就是已登入狀態。agent token 需要 `browser:profiles` scope 才能開這種 task。

開著的 task 會列在 dock 裡。Take over 只暫停那一個 task，其他照常進行；Hand back 讓它繼續；Stop 會關掉它的分頁。

### Browser API

桌面上的 Chromium 也會開放 [Chrome DevTools Protocol](https://chromedevtools.github.io/devtools-protocol/)（CDP），透過 web port 的 `/api/browser` 連線。瀏覽器工具就能用網頁結構和元素參照操作，不用靠像素，操作的也是使用者正在看的那個視窗。有三種用法：

| | 適合 | 網頁密碼 |
|---|---|---|
| [Playwright MCP](https://github.com/microsoft/playwright-mcp) | 支援 MCP 的 agent，例如 Claude Code | `Authorization` header |
| [agent-browser](https://github.com/vercel-labs/agent-browser) CLI | 只有 shell 的 agent：script、`claude -p`、Codex | WebSocket URL 帶 `token` |
| 直接用 CDP | 自己寫程式，例如 Playwright、Puppeteer | `Authorization` header |

Playwright MCP 在桌面自己的 MCP server 之外，再給 agent 一組瀏覽器工具。它的回應會附上頁面 snapshot，比較佔 context：

```shell
claude mcp add browser -- npx @playwright/mcp@latest \
  --cdp-endpoint http://localhost:6080/api/browser \
  --cdp-header "Authorization: Bearer secret"
```

agent-browser 是 shell 指令，任何 agent 都能跑，snapshot 也是 agent 需要時才拿。它不能帶 header，`http://` 位址的路徑也會被丟掉，所以要給完整的 WebSocket URL，密碼放在 `token`：

```shell
WS=$(curl -s -H 'Authorization: Bearer secret' \
  http://localhost:6080/api/browser/json/version | jq -r .webSocketDebuggerUrl)
agent-browser --cdp "$WS?token=secret" open https://example.com
agent-browser snapshot
```

沒設 `WEB_PASSWORD` 時，`agent-browser --cdp http://localhost:6080` 就夠了。這時 port 只開給本機：`-p 127.0.0.1:6080:80`。

自己寫的程式就跟連一般 Chromium 一樣：

```js
const browser = await chromium.connectOverCDP('http://localhost:6080/api/browser', {
  headers: { Authorization: 'Bearer secret' },
});
```

- Chromium 沒開時，第一個請求會在桌面上把它開起來。如果已經開著一個用別的方式啟動的 Chromium，請求會回 503，把它關掉再試一次。
- Chromium 只在容器內的 127.0.0.1:9222 監聽，agent 透過 web port 加上網頁密碼連進來。同樣的路徑也在根目錄提供（`/json/version`、`/devtools/...`），給會丟掉路徑的 client 用。
- `token` 只在這些路徑有效。密碼會留在 shell history 和 process 列表裡，client 能帶 header 時優先用 header。
- CDP 能控制整個瀏覽器，包括這個 profile 的 cookie 和已儲存的密碼。

### 保留瀏覽器登入狀態

Chromium 的 cookie 和登入狀態存在桌面使用者的家目錄，容器刪掉就沒了。要保留就把家目錄掛成 volume：root 是 `/root`，有設 `USER` 時是 `/home/<USER>`。

```shell
docker run -p 6080:80 -e WEB_PASSWORD=secret \
  -v deskduet-home:/root -v /dev/shm:/dev/shm ghcr.io/fcwu/deskduet
```

`docker stop` 時，`vncd` 會先透過 DevTools protocol 關閉 Chromium，讓它把 cookie 寫回磁碟。請用 `docker stop` 停容器，`docker kill` 會跳過這一步。

## 疑難排解

1. Chromium crash：給容器更多共享記憶體，`-v /dev/shm:/dev/shm` 或 `--shm-size 2g`，見 https://github.com/fcwu/deskduet/issues/112
2. `docker pull` 回 `manifest unknown`：tag 前面加 release 版本，例如 `7.0.0-ubuntu-26.04-xfce4`。
3. 登入時自動執行程式：放 `.desktop` 檔到桌面使用者的 `~/.config/autostart`，或用 [額外程式](#額外程式)。

## 授權

見 LICENSE 檔。

# Nyx-Pi: Blood server and Rune web app

Contract between the server (`server/`, Blood 0.0.19) and the web app (`web/`, Rune compiled to WebAssembly).

## Rules
- Every `/api/*` route except `/api/session`, `/api/login` and `/api/setup` answers `401 {"error":"login required"}` without a valid session. So does `/ws/terminal`, before the upgrade.
- Session cookie: `nyx_session`, 32 random bytes in hex, `HttpOnly; SameSite=Strict; Path=/; Max-Age=43200`, plus `Secure` when `X-Forwarded-Proto` is `https`. Sessions live in memory; the server stores only a hash of each token.
- Every `POST` must carry the header `X-Nyx: 1` and, when `Origin` is present, an `Origin` whose host equals `Host`. Otherwise `403`. `/ws/terminal` requires a matching `Origin`.
- Errors are `{"error": "<short text for a person>"}` with a 4xx or 5xx status.
- The Wi-Fi radio can't be turned off. Wi-Fi onboarding belongs to the separate `nyx-onboard` daemon; this server never manages the hotspot; it only joins networks you pick in the Network page.
- There is no Display page or API. The `display` part of `/api/overview` stays for the old page only.

## Routes
| Route | Request | Answer |
|---|---|---|
| `GET /api/session` | | `{"authenticated":bool,"configured":bool}` (`configured`: a password has been set) |
| `POST /api/login` | `{"password":str}` | `200 {"ok":true}` + cookie; `401` wrong; `429` too many tries |
| `POST /api/setup` | `{"password":str}` | first visit only: saves the password and logs in, `200 {"ok":true}` + cookie; `400` too short or not saved; `409` a password file already exists |
| `POST /api/logout` | | `{"ok":true}`, ends the session |
| `GET /api/overview` | | see `server/status.blood` `Overview` |
| `GET /api/network/status` | | see `Network` |
| `POST /api/network/scan` | | `{"networks":[{"ssid":str,"signal":0-100,"security":str,"active":bool,"saved":bool}]}`, strongest first, one per SSID |
| `POST /api/network/connect` | `{"ssid":str,"password":str}` | `{"ok":true}` or an error |
| `GET /api/bluetooth/status` | | `{"powered":bool,"pairable":bool,"discoverable":bool,"devices":[{"mac":str,"name":str,"paired":bool,"trusted":bool,"connected":bool}]}` |
| `POST /api/bluetooth/scan` | | same answer as `status`, after about 8 s of discovery |
| `POST /api/bluetooth/{pair,connect,disconnect,forget}` | `{"mac":str}` | `{"ok":true}` or an error |
| `GET /api/usb` | | `{"devices":[{"port":str,"name":str,"id":"vvvv:pppp","speed_mbps":u64,"power_ma":u64,"hub":bool,"internal":bool}],"free_ports":u64}` |
| `GET /ws/terminal` | WebSocket | see below |

## Terminal WebSocket
- Client to server: **binary** frames are keyboard bytes; **text** frames are JSON, only `{"type":"resize","cols":u16,"rows":u16}`.
- Server to client: **binary** frames are PTY output; a **text** frame `{"type":"exit","code":number|null}` precedes the close.
- One login shell (`bash -l`, `TERM=xterm-256color`) per connection, 24x80 until the first resize, at most 4 at a time. Closing the socket kills the shell.

## Static files
`/` serves the Rune app (`web/dist/`). Files come from a fixed list built at start, never from a request path. `.wasm` is `application/wasm`.

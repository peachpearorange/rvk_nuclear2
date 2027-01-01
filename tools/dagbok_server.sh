#!/bin/bash
# Sets up the receiver for play logs from RVK Nuclear at /rvk/dagbok, behind Caddy. Run as root. It can be run again to update.
# The receiver is a user of its own (rvk-log) that can write in one folder and nowhere else; the user `agent` can read that folder.
# To take it away: systemctl disable --now rvk-log; put /etc/caddy/Caddyfile.before-rvk back; systemctl reload caddy
set -euo pipefail
[ "$(id -u)" = 0 ] || { echo "Run this as root."; exit 1; }
caddy=/etc/caddy/Caddyfile; dir=/var/lib/rvk-log
id rvk-log &>/dev/null || useradd --system --no-create-home --home-dir "$dir" --shell /usr/sbin/nologin rvk-log
install -d -o rvk-log -g agent -m 2750 "$dir"
cat > /usr/local/bin/rvk-log <<'PYTHON'
#!/usr/bin/python3
"""Takes in play logs and comments from RVK Nuclear. Only stores small JSON of a known shape; never runs or serves anything it was sent.
Listens on localhost behind Caddy, as a user of its own. Settings: RVK_DIR (where to keep it), RVK_PORT."""
import base64, binascii, json, os, re, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

DIR, PORT = os.environ.get("RVK_DIR", "/var/lib/rvk-log"), int(os.environ.get("RVK_PORT", "7795"))
FROM = {"https://peachpearorange.github.io"}
BODY, SESSION, TOTAL, DAYS = 900_000, 30_000_000, 5_000_000_000, 180
SID = re.compile(r"[0-9a-f]{16}\Z"); lock = threading.Lock(); rate = {}; used = [0, 0.0]  # rate: address -> (minute, requests, bytes), only in memory

def sweep():
    """delete what is too old and count the rest"""
    total, old = 0, time.time() - DAYS * 86400
    for f in os.scandir(DIR):
        if not f.is_file(follow_symlinks=False): continue
        s = f.stat()
        if s.st_mtime < old: os.unlink(f.path)
        else: total += s.st_size
    used[:] = [total, time.time()]

def clean(q):
    """the same message with only what we expect in it, or None"""
    num = lambda x: isinstance(x, (int, float)) and not isinstance(x, bool) and abs(x) < 1e14
    if not isinstance(q, dict) or q.get("v") != 1 or not isinstance(q.get("s"), str) or not SID.match(q["s"]): return None
    if not isinstance(q.get("n"), int) or not 0 <= q["n"] < 10**6 or not num(q.get("at")): return None
    o = {"s": q["s"], "n": q["n"], "at": q["at"]}
    if "c" in q:
        if not (isinstance(q["c"], str) and isinstance(q.get("st"), str) and num(q.get("t"))): return None
        o.update(t=q["t"], c=q["c"][:4000], st=q["st"][:12000])
        p = q.get("pic")
        if isinstance(p, str) and p.startswith("data:image/jpeg;base64,"):
            try: b = base64.b64decode(p[23:], validate=True)
            except (binascii.Error, ValueError): return None
            if b[:3] == b"\xff\xd8\xff": o["pic"] = b
        return o
    e = q.get("e")
    if not isinstance(e, list) or len(e) > 20000: return None
    for x in e:
        if not (isinstance(x, list) and len(x) == 2 and num(x[0]) and isinstance(x[1], str) and len(x[1]) <= 1000): return None
    o["e"] = e
    return o

class H(BaseHTTPRequestHandler):
    server_version, sys_version, timeout = "rvk", "", 20
    def log_message(self, *a): pass  # no addresses anywhere
    def done(self, code):
        self.send_response(code); o = self.headers.get("Origin", "")
        if o in FROM: self.send_header("Access-Control-Allow-Origin", o); self.send_header("Vary", "Origin")
        self.send_header("Content-Length", "0"); self.send_header("Connection", "close"); self.end_headers(); self.close_connection = True
    def do_GET(self): self.done(404)
    def do_POST(self):
        try: n = int(self.headers.get("Content-Length", ""))
        except ValueError: return self.done(411)
        if self.path != "/rvk/dagbok" or self.headers.get("Origin") not in FROM: return self.done(403)
        if not 0 < n <= BODY: return self.done(413)
        who, now = self.headers.get("X-Forwarded-For", "?").split(",")[-1].strip(), int(time.time() // 60)
        with lock:
            if len(rate) > 5000: rate.clear()
            m, c, b = rate.get(who, (now, 0, 0))
            if m != now: c = b = 0
            rate[who] = (now, c + 1, b + n)
            if c >= 60 or b + n > 12_000_000: return self.done(429)
        raw = self.rfile.read(n)
        try: q = clean(json.loads(raw))
        except (ValueError, RecursionError): q = None
        if q is None: return self.done(400)
        with lock:
            if time.time() - used[1] > 3600: sweep()
            if used[0] + n > TOTAL: return self.done(507)
            path = f"{DIR}/{q['s']}.jsonl"; size = os.path.getsize(path) if os.path.exists(path) else 0
            if size + n > SESSION: return self.done(413)
            pic = q.pop("pic", None)
            if pic:
                q["pic"] = f"{q['s']}-{q['n']}.jpg"
                with open(f"{DIR}/{q['pic']}", "wb") as f: f.write(pic)
            with open(path, "a") as f: f.write(json.dumps(q, ensure_ascii=False) + "\n")
            used[0] += n
        self.done(204)

if __name__ == "__main__":
    os.umask(0o027); os.makedirs(DIR, exist_ok=True); sweep()
    s = ThreadingHTTPServer(("127.0.0.1", PORT), H); s.daemon_threads = True; s.serve_forever()
PYTHON
chmod 755 /usr/local/bin/rvk-log
cat > /etc/systemd/system/rvk-log.service <<'UNIT'
[Unit]
Description=Play logs from RVK Nuclear
After=network.target
[Service]
ExecStart=/usr/local/bin/rvk-log
User=rvk-log
Group=rvk-log
Restart=always
RestartSec=2
UMask=0027
ProtectSystem=strict
ReadWritePaths=/var/lib/rvk-log
ProtectHome=true
PrivateTmp=true
PrivateDevices=true
NoNewPrivileges=true
CapabilityBoundingSet=
ProtectKernelTunables=true
ProtectKernelModules=true
ProtectControlGroups=true
ProtectProc=invisible
RestrictAddressFamilies=AF_INET
IPAddressDeny=any
IPAddressAllow=localhost
RestrictNamespaces=true
LockPersonality=true
MemoryMax=300M
TasksMax=64
[Install]
WantedBy=multi-user.target
UNIT
systemctl daemon-reload; systemctl enable rvk-log; systemctl restart rvk-log
if ! grep -q '/rvk/dagbok' "$caddy"; then
  cp "$caddy" "$caddy.before-rvk"
  # first thing inside the site's block
  awk '{ print } !done && /^[a-z0-9].*\{[ \t]*$/ { print "\thandle /rvk/dagbok {\n\t\treverse_proxy localhost:7795\n\t}"; done = 1 }' "$caddy.before-rvk" > "$caddy"
  if ! caddy validate --adapter caddyfile --config "$caddy" >/tmp/rvk-caddy.$$ 2>&1; then cat /tmp/rvk-caddy.$$; cp "$caddy.before-rvk" "$caddy"; echo "Caddy did not accept the change; put back as it was."; exit 1; fi
  rm -f /tmp/rvk-caddy.$$; systemctl reload caddy
fi
sleep 1; code=$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:7795/ || true)
[ "$code" = 404 ] && echo "Ready: the receiver is running." || { echo "The receiver does not answer:"; systemctl --no-pager status rvk-log; exit 1; }

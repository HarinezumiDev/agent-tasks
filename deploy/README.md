# Self-hosting on this machine

Production copy: `/home/pi/agent-tasks`
Development copy: `/home/pi/lab/agent-tasks`

The service listens on `127.0.0.1:6650`. The Cloudflare tunnel maps
`tasks.h-net.work` to that port, so the app is only exposed through the tunnel.

## Install / update

```bash
# from the development checkout, copy changes to production
rsync -a --exclude 'target/' --exclude 'storage/' --exclude '.env' \
  /home/pi/lab/agent-tasks/ /home/pi/agent-tasks/

cd /home/pi/agent-tasks
cargo build --release
sudo systemctl restart agent-tasks
```

First-time setup:

```bash
sudo install -m 644 deploy/agent-tasks.service /etc/systemd/system/agent-tasks.service
sudo systemctl daemon-reload
sudo systemctl enable --now agent-tasks
```

Configuration lives in `/home/pi/agent-tasks/.env` (mode `600`). The SQLite
database lives in `/home/pi/agent-tasks/storage/`.

## Operations

```bash
systemctl status agent-tasks
journalctl -u agent-tasks -f
curl http://127.0.0.1:6650/health
```

`COOKIE_SECURE=true` is required in production because the public URL is HTTPS.

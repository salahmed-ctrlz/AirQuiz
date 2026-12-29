# Hosting AirQuiz

Use this when several teachers share one AirQuiz, or people join from different places. For one classroom, the desktop program is simpler.

## Docker

```bash
curl -O https://raw.githubusercontent.com/salahmed-ctrlz/AirQuiz/main/compose.yaml
docker compose up -d
docker compose logs airquiz
```

The log shows a setup token. Open `http://your-server:8080/teacher`, enter the token, and create the first account. That account can add teachers in Settings. Each teacher sees only their own quizzes and results.

## HTTPS

Put a reverse proxy in front before using it over the internet: passwords and answers should not travel in the clear. With [Caddy](https://caddyserver.com) this is the whole configuration:

```
quiz.example.org {
    reverse_proxy 127.0.0.1:8080
}
```

Then tell AirQuiz about it, in a `.env` file next to `compose.yaml`:

```
AIRQUIZ_PUBLIC_URL=https://quiz.example.org
AIRQUIZ_TRUST_PROXY=true
```

Change the port line in `compose.yaml` to `127.0.0.1:8080:8080` as well, so nobody can go around the proxy. Set `AIRQUIZ_TRUST_PROXY` only when that is done; otherwise visitors could pretend to have any address.

The proxy must pass WebSockets through. Caddy does so by itself; with nginx, set the `Upgrade` and `Connection` headers.

## Settings

| Variable | Default in Docker | |
|---|---|---|
| `AIRQUIZ_MODE` | `hosted` | `local` is for one person on one computer |
| `AIRQUIZ_DATA_DIR` | `/data` | database and pictures |
| `AIRQUIZ_LISTEN` | `0.0.0.0:8080` | |
| `AIRQUIZ_PUBLIC_URL` | | used in links and QR codes |
| `AIRQUIZ_TRUST_PROXY` | `false` | |
| `AIRQUIZ_LOG` | `info` | `debug` for more |

## Backups

```bash
docker compose exec airquiz airquiz-server backup /data/backup.zip
docker compose cp airquiz:/data/backup.zip .
```

To restore, stop the server first:

```bash
docker compose stop
docker compose run --rm -v "$PWD/backup.zip:/backup.zip:ro" airquiz restore /backup.zip
docker compose start
```

AirQuiz runs as a single process. Do not start two on the same data folder.

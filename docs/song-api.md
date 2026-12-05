# Song API

Sonora can expose its current playback state to local apps, widgets, websites and other devices through a small HTTP and WebSocket server.

## Settings

Open **Settings → Now Playing → Song API**.

- **Enable Song API server** starts or stops the listener for the current Sonora session.
- **Start Song API when Sonora launches** starts it automatically on the next launch.
- **Bind address** accepts an IP address such as \`127.0.0.1\`, \`0.0.0.0\` or an IPv6 address.
- **Port** must be between \`1\` and \`65535\`.
- **Authentication token** is optional. When set, requests must include it as a bearer token. WebSocket clients running in browsers can pass it as the \`token\` query parameter.

The default listener is \`127.0.0.1:8750\`, so it is only reachable from the same computer. Use \`0.0.0.0\` to listen on all network interfaces. Do this only on a trusted network and set an authentication token when other devices can reach the listener.

The endpoint URLs shown in Settings use \`127.0.0.1\` when the listener binds to an unspecified address (\`0.0.0.0\` or \`::\`).

## HTTP endpoints

All endpoints are under \`/api/v1\`:

| Method | Path | Description |
| --- | --- | --- |
| \`GET\` | \`/api/v1/current\` | Current track, playback state, position and lyrics |
| \`GET\` | \`/api/v1/lyrics\` | Current lyrics, or \`null\` when unavailable |
| \`GET\` | \`/api/v1/health\` | Listener health |

For example:

\`\`\`sh
curl http://127.0.0.1:8750/api/v1/current
\`\`\`

With authentication:

\`\`\`sh
curl -H "Authorization: Bearer YOUR_TOKEN" \\
  http://127.0.0.1:8750/api/v1/current
\`\`\`

The current snapshot has this shape:

\`\`\`json
{
  "track": {
    "id": "provider-track-id",
    "title": "Track title",
    "artist": "Artist",
    "album": "Album",
    "artwork": "https://example.com/artwork.jpg",
    "duration_ms": 214000
  },
  "playback": {
    "state": "playing",
    "position_ms": 52300,
    "duration_ms": 214000
  },
  "lyrics": {
    "source": "lyrics-provider",
    "instrumental": false,
    "word_synced": true,
    "content": {
      "type": "synced",
      "data": {
        "lines": [
          {
            "start_ms": 51000,
            "end_ms": 54500,
            "text": "Example lyric line",
            "romanized": null,
            "voice": "lead",
            "words": [
              { "start_ms": 51000, "end_ms": 51800, "text": "Example" },
              { "start_ms": 51800, "end_ms": 54500, "text": "line" }
            ],
            "secondary": []
          }
        ]
      }
    }
  }
}
\`\`\`

\`track\` is \`null\` when nothing is playing. \`lyrics\` is \`null\` until lyrics are available. Plain lyrics use \`content.type: "plain"\` with a \`text\` field; synchronized lyrics use \`content.type: "synced"\` and provide line and optional word timestamps. All timestamps are milliseconds from the start of the track. Lines can include romanization, alternate vocal lanes and lead/counter voice information. Lyrics without word timestamps still include their line timing.

## WebSocket

Connect to:

\`\`\`text
ws://127.0.0.1:8750/ws
\`\`\`

When a token is configured, browser clients can use:

\`\`\`text
ws://127.0.0.1:8750/ws?token=YOUR_URL_ENCODED_TOKEN
\`\`\`

Non-browser clients may also send \`Authorization: Bearer YOUR_TOKEN\` during the WebSocket handshake.

Treat a copied URL that contains a token query parameter as a secret. Prefer the `Authorization` header for HTTP clients where possible, and avoid putting tokenized URLs in logs or shared browser history.

Every connection receives an initial \`snapshot\` message. Subsequent messages are JSON objects with an \`event\`, \`server_time_ms\` and the latest complete \`data\` snapshot.

| Event | When it is sent |
| --- | --- |
| \`track_changed\` | The current track changes |
| \`pause\` | Playback is paused |
| \`resume\` | Playback resumes |
| \`seek\` | Playback position jumps |
| \`stop\` | The current track stops |
| \`lyrics_changed\` | The selected lyrics change |
| \`position\` | Playback position or other snapshot data changes |
| \`snapshot\` | Initial state, or a fresh state after a client falls behind |

Position snapshots follow Sonora's playback clock and are sent only when the snapshot changes. Clients can interpolate the displayed position between messages using \`server_time_ms\`. If a client cannot keep up with the bounded event queue, it receives a fresh \`snapshot\` rather than an incomplete event history.

Clients should reconnect with a short backoff after a connection closes. Every successful reconnect starts with a new \`snapshot\`, so a client does not need to replay missed events.

## Browser example

\`\`\`js
const url = "ws://127.0.0.1:8750/ws";
let retryDelay = 500;

function connect() {
  const socket = new WebSocket(url);

  socket.addEventListener("open", () => {
    retryDelay = 500;
  });

  socket.addEventListener("message", ({ data }) => {
    const message = JSON.parse(data);
    const current = message.data;

    console.log(message.event, current.track, current.playback);
  });

  socket.addEventListener("close", () => {
    setTimeout(connect, retryDelay);
    retryDelay = Math.min(retryDelay * 2, 10_000);
  });
}

connect();

The API is read-only. It does not expose playback controls or provider credentials.

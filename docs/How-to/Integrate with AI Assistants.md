---
type: How-to
---

#[[Integration]] #[[Emit/CLI JSON]]

Scraps integrates with AI assistants in two ways. **CLI + JSON is the primary
path** because shell commands plus structured output are the lowest-friction
contract any agent can use. MCP is supported for clients that expect Model
Context Protocol tools.

## CLI + JSON (recommended)

Any assistant with shell access can query Scraps without a long-running
server.

```bash
❯ scraps search "rust cli" --logic and --json
❯ scraps get "Tutorial/Getting Started" --json
❯ scraps get "Tutorial/Getting Started" --heading "Install" --json body
❯ scraps get "Tutorial/Getting Started" --json code_blocks
❯ scraps get "Tutorial/Getting Started" --json images
❯ scraps links "Tutorial/Getting Started" --json
❯ scraps backlinks "Reference/Configuration" --json
❯ scraps tag list --json
❯ scraps type list --json
❯ scraps todo --status all --json
```

Every result names a scrap by its `key`, next to the `title` readers see and
its `ctx`; pass the `key` back to read or traverse that scrap. The older
`scraps get <name> --ctx <ctx>` form is still supported.

`scraps get --json` defaults to `key`, `title`, `ctx`, and `body`. It can project
specific fields (`key`, `title`, `ctx`, `body`, `headings`, `code_blocks`, `images`, `type`,
`description`, `generated`, `verified`, `sources`, `resource`, `status`,
`superseded_by`) so an agent can avoid loading full bodies when it only needs
structure or examples.
`scraps links --json` returns outbound `link`, `embed` and `source` references
with optional heading targets; `backlinks` stays a scrap-level inbound lookup
and says by which kinds each scrap links in.

The full command map is in [[Reference/CLI Overview]]. Each command's `--help`
documents flags and JSON shape.

### Bundled LLM Wiki skills and agents

For Claude Code and Codex users, the official **llm-wiki plugin** packages
[Karpathy](https://gist.github.com/karpathy/442a6bf555914893e9891c11519de94f)-style
*Ingest / Query / Lint* workflows around the CLI. The Claude Code agents add
purpose-driven lint handling and a default Scraps LLM Wiki schema grounded in
the official docs:

<https://github.com/boykush/scraps/tree/main/plugins/llm-wiki>

| Skill / Agent | Role |
|---|---|
| `/ingest` | Add a new scrap from a prompt, URL, or markdown; update cross-links |
| `/query` | Answer a question against the wiki with `[[Title]]` citations |
| `lint-rule-handler` agent | Purpose-driven wiki health checks, one or a few rules at a time |
| `scraps-llm-wiki-schema` agent | Explain Scraps tool usage from the official docs and map LLM Wiki practice to `ingest`, `query`, and `lint-rule-handler` |

Install instructions live in the plugin README so that marketplace browsers
have everything in one place.

### Personal knowledge management skills

Where llm-wiki has the model maintain the wiki, the **pkm plugin** is for a
wiki you write for yourself. Its skills keep what the model summarized apart
from what you understood:

<https://github.com/boykush/scraps/tree/main/plugins/pkm>

| Skill | Role |
|---|---|
| `/learn` | Explain a source on the pages you already have, check comprehension, and write only what passed |
| `/recall` | Ask you to recall the pages confirmed long ago, and renew the confirmation of those you still hold |
| `/digest` | Record an article or talk as one short linked page, without dialogue unless the URL leads to a more primary source |

## MCP (for MCP-compatible clients)

Scraps ships an MCP server for clients that prefer the Model Context
Protocol. It serves over stdio by default, or over Streamable HTTP with
`--http` so a single process can back every repository on your machine:

```bash
❯ scraps -C ~/path/to/your/wiki mcp serve --http
```

This listens on `127.0.0.1:1113` and serves MCP at
`http://127.0.0.1:1113/mcp`. Every repository points its client at that one
URL, so the wiki path is configured once — on the server — instead of in
each repository. One process serves one wiki; run a second process on
another port to serve another.

Only loopback `Host` headers are accepted by default, which is what stops
DNS rebinding attacks against a server running on your machine. Reaching
it through a reverse proxy or tunnel under a real hostname means naming
that hostname:

```bash
❯ scraps -C ~/path/to/your/wiki mcp serve --http 0.0.0.0:1113 \
    --allowed-host mcp.example.com
```

`--allowed-host` is repeatable, and it adds to the loopback default rather
than replacing it, so a port-forward or a local `curl` still reaches the
same process. Scraps itself has no authentication: whatever can reach the
endpoint can read the wiki, so the access control belongs in the proxy.

The server is bundled as a plugin so installation and tool specifications
stay together:

<https://github.com/boykush/scraps/tree/main/plugins/mcp-server>

To register the running server with Claude Code manually, without the
plugin:

```bash
❯ claude mcp add --transport http scraps http://127.0.0.1:1113/mcp
```

For a single repository, stdio needs nothing running — the client spawns
Scraps itself:

```bash
❯ claude mcp add scraps -- scraps -C ~/path/to/your/wiki mcp serve
```

Replace `~/path/to/your/wiki` with the directory containing `.scraps.toml`.

For most read-shaped agent workflows, the CLI + JSON path above is simpler:
nothing to keep running, no MCP client implementation required, works with
any shell-capable agent. MCP is the right choice when your agent already
expects MCP tools as its integration surface, and `--http` is the right
transport when several repositories share one wiki.

### Tracing

A server that others reach can report what it serves. Name an OTLP endpoint
in its environment and it exports one OpenTelemetry span per MCP request;
leave it unset and nothing is exported:

```bash
❯ OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318 \
  OTEL_SERVICE_NAME=wiki \
    scraps -C ~/path/to/your/wiki mcp serve --http
```

The spans follow OpenTelemetry's
[semantic conventions for MCP](https://github.com/open-telemetry/semantic-conventions-genai/blob/main/docs/gen-ai/mcp.md),
so a tool call shows up as `tools/call search_scraps` rather than as an
anonymous `POST /mcp`. The exporter reads the SDK's standard
[`OTEL_*` variables](https://opentelemetry.io/docs/specs/otel/configuration/sdk-environment-variables/)
and speaks OTLP over plain HTTP only — no TLS and no gRPC — so point it at
a collector next to the server rather than at a backend across the
internet.

Tool arguments and error messages stay off the spans, because a search
query says what a session was working on. Setting
`OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT=true` records them.

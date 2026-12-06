# now web

SvelteKit 3, Tailwind CSS 4, and Lucide icons for the `now` personal OS.

```text
bun install
bun run dev        # http://127.0.0.1:5173, proxies /api to :8787
bun run check
bun run build      # static output in build/, served by now-server
```

Start the Rust API first:

```text
cargo run -p now-server
```

The UI never routes or computes by itself. It calls `/api` and renders the
result. Folder icons are Lucide SVGs; Thai text uses Fontsource Noto Sans Thai.

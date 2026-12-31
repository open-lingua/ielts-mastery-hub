# IELTS Mastery Hub — Agent Context

## Description
Desktop IELTS preparation platform with timed reading, listening, AI-graded writing, and exam simulations — built with Tauri@2 + React@19.

## Tech Stack
| Layer    | Technology                              | Location   |
|----------|-----------------------------------------|------------|
| Backend  | Rust, Tauri@2                           | `apps/desktop-server` |
| Frontend | React@19, TypeScript  | `apps/desktop-ui`   |

## Dev & Build Commands

```bash
# Install dependencies
npm install

# Run in development mode (starts both Rust + Vite dev server)
npm run tauri

# Build for production
npm run tauri:build
```

> Rust is compiled by Tauri automatically. Do not run `cargo` commands for the app binary directly unless working on isolated Rust logic.

## Tauri IPC — How the Two Layers Communicate

- **Commands**: Frontend calls Rust functions via `invoke('command_name', { args })`. Commands are defined in `apps/desktop-server/src/commands/`.
- **Events**: Rust emits events via `app_handle.emit(...)`. Frontend listens with `listen('event_name', handler)` from `@tauri-apps/api/event`.
- All command arguments and return types must be serializable (`serde::Serialize` / `serde::Deserialize` on Rust side; matching TypeScript interfaces on frontend).

## Naming Conventions (Shared Rust ↔ TypeScript)

| Concept         | Rust              | TypeScript          |
|-----------------|-------------------|---------------------|
| Command names   | `snake_case`       | `snake_case` string in `invoke()` |
| Event names     | `snake_case`       | `snake_case` string in `listen()` |
| Struct fields   | `snake_case`       | `camelCase` (auto via `serde(rename_all = "camelCase")`) |
| Types/Interfaces| `PascalCase`       | `PascalCase`        |

## Monorepo Structure

```
/
├── src/
│   ├── core/          # Rust / Tauri 2 backend
│   │   ├── src/
│   │   ├── Cargo.toml
│   │   ├── tauri.conf.json
│   │   └── tauri.windows.msi.conf.json  # generated Windows MSI/WiX version overlay — do not hand-edit
│   └── ui/            # React / TypeScript frontend
│       ├── src/
│       ├── index.html
│       └── vite.config.ts
├── CLAUDE.md
├── package.json
└── [YOUR CONFIG FILE e.g. .env, turbo.json, etc.]
```

## Layer-Specific Context Files

Before modifying code in a layer, read the corresponding context file (both files are identical — pick either):

- **`apps/desktop-server/*`** (Rust/Tauri backend): `apps/desktop-server/AGENTS.md` or `apps/desktop-server/CLAUDE.md` — both files have identical content.
- **`apps/desktop-ui/*`** (React/TS frontend): `apps/desktop-ui/AGENTS.md` or `apps/desktop-ui/CLAUDE.md` — both files have identical content.

## Project Documentation

- **`docs/frontend_architecture.md`** — frontend architecture overview; read before making structural UI changes.
- **`docs/backend_architecture.md`** — backend architecture overview; read before making structural backend changes.
- **`docs/product.md`** — product requirements and feature specs; read before adding or changing features.
- **`docs/folder-structure.md`** — detailed folder structure reference.

## Environment Variables & Config

- Frontend env vars: defined in `.env` / `.env.local` — must be prefixed with `VITE_` to be exposed.
- Tauri config: `apps/desktop-server/tauri.conf.json` — controls permissions, window settings, bundle identifiers. `apps/desktop-server/tauri.windows.msi.conf.json` is a generated overlay (see `scripts/sync-msi-version.mjs`) applied only for Windows MSI builds; never hand-edit it.
- **Never expose secrets to the frontend** — secrets must stay in the Rust layer.
- Key env vars in use:
  - `VITE_[YOUR KEY]` — [YOUR PURPOSE]
  - `[YOUR RUST ENV VAR]` — [YOUR PURPOSE]

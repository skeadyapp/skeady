# Skeady

## Stack

- Rust (stable, edition 2024), TypeScript
- Desktop: GPUI, gpui-kit
- Mobile: React Native, Expo
- Shared core: Rust
- Sync server: Rust, Rusma, SQLite
- Authentication: Elysia, Better Auth
- Dashboard: TanStack Start
- Monorepo: Cargo workspace, Bun workspaces, Turborepo
- Lint / format: Biome, rustfmt, clippy

## Repository layout

- `apps/desktop/`: GPUI desktop application
- `apps/mobile/`: React Native + Expo mobile application
- `apps/server/`: Rust sync server
- `apps/sid/`: Elysia + Better Auth authentication service
- `apps/dashboard/`: TanStack Start dashboard
- `apps/docs/`: documentation site
- `crates/`: shared Rust crates
- `packages/`: shared TypeScript packages
- `docs/`: architecture decisions, technical spikes, project plans

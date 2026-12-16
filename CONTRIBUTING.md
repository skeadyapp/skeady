# Contributing

## Commits

Commits follow Conventional Commits.

Format: `<type>(<scope>): <summary>`

Types: build, chore, ci, docs, feat, fix, perf, refactor, revert, style, test.

Scopes are the affected directory, crate, or package when useful, such as `desktop`, `mobile`, `server`, `sid`, `dashboard`, `core`, `storage`, `sync`, or `repo`.

Examples:

- `feat(desktop): add task list`
- `fix(sync): avoid duplicate changes on retry`
- `docs(adr): choose the notes crdt library`

Summary rules:

- Use English, imperative mood, lowercase first letter, no trailing period.
- Keep the summary under 72 characters.
- Add a body when the change needs context.
- Mark breaking changes with `!` after the type/scope or a `BREAKING CHANGE:` footer.

## Setup

```bash
bun install
```

Husky installs the `commit-msg` hook through the `prepare` script. The hook runs commitlint with `@commitlint/config-conventional` on every commit.

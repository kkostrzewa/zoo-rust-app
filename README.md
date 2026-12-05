# zoo-rust-app

Part of the demo for **[Feeding the Zoo: Keeping AI Instructions and Shared Standards Fresh Across GitHub Repos](https://dot-star.blogspot.com/)** on dot-star.
<!-- TODO: point the link at the post itself once it's published -->

A tiny Rust app that works out how much the zoo animals eat. The code doesn't
matter. What matters is how the repo consumes the shared Zoo standards and
overrides them locally:

- `rustfmt.toml` and `clippy.toml` are **generated**: the zoo-standards base
  deep-merged with `.standards/local/*` (here, a wider `max_width` and a higher
  argument-count threshold).
- `.github/instructions/zoo-rust-app.instructions.md` adds repo-specific Copilot
  review guidance on top of the managed `zoo-*.instructions.md` files.

```bash
cargo run
```

## Standards

This repo receives shared standards from [zoo-standards](https://github.com/kkostrzewa/zoo-standards). A scheduled
workflow (`.github/workflows/zoo-sync.yml`) opens a PR when they change.

| You may edit | Managed (don't edit; override instead) |
| --- | --- |
| `.editorconfig` **below** the END marker | `.editorconfig` above the END marker |
| `.standards/local/rustfmt.toml`, `.standards/local/clippy.toml` | `rustfmt.toml`, `clippy.toml` (generated) |
| `.github/instructions/<repo>.instructions.md` | `.github/instructions/zoo-*.instructions.md` |

To opt out of a managed file entirely, list it under `exclude:` in `.standards/zoo.yml`.

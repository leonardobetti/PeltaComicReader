# Pelta Comic Reader — Landing Site

Marketing site built with Astro, Tailwind CSS, and Motion. Clean Apple-style design.

## Quick Start

```bash
# Development
bun run dev:site

# Build
bun run build:site
```

Opens at [http://localhost:4321](http://localhost:4321)

## Structure

```
apps/site/
├── src/
│   ├── components/    # Astro components
│   ├── layouts/       # Page layouts
│   └── pages/         # Routes
├── public/            # Static assets
└── astro.config.mjs   # Astro config
```

## Tech Stack

- **Astro** — static site generator
- **Tailwind CSS** — utility-first styling
- **Motion** — animations
- **TypeScript** — type safety

## Deployment

Static site deployed to Netlify. Push to main triggers automatic deploy.

## Contributing

Changes here don't affect the reader apps. See [../../docs/CONTRIBUTING.md](../../docs/CONTRIBUTING.md) for guidelines.
